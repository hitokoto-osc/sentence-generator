use std::collections::BTreeMap;

use crate::bundle::category::{CategoryUnitCollection, ImportFrom};
use crate::bundle::diff::{compare_and_update_categories, compare_and_update_category_sentences};
use crate::bundle::io::write_pretty_json;
use crate::bundle::sentence::{BundleSentence, BundleSentenceCollection};
use crate::ctx::AppContext;
use crate::db::models::Sentence;
use crate::error::Result;
use crate::git::{GitAuth, GitSignature};
use crate::task::TaskState;

pub async fn run_once(ctx: &AppContext, state: &mut TaskState) -> Result<()> {
    let auth = GitAuth::from_config(&ctx.config)?;
    let signature = GitSignature::from_config(&ctx.config);

    tracing::info!("Sync remote repository");
    ctx.git
        .sync_hard_reset(&ctx.config.core_workdir, &ctx.config.git_branch, &auth)?;

    let mut scoped = state.clone();
    let (remote_categories, remote_sentences, total) = fetch_remote_data(ctx).await?;

    tracing::info!("Diff categories data");
    let categories_changed =
        compare_and_update_categories(&mut scoped.categories, &remote_categories)?;

    let mut changed = categories_changed;
    if categories_changed {
        scoped.sentences = remote_sentences;
        scoped.version.update_categories_record(&scoped.categories);
    } else {
        tracing::info!("Diff sentences data");
        for category in &scoped.categories.clone() {
            let key = &category.category.key;
            let remote = remote_sentences.get(key).cloned().unwrap_or_default();
            let local = scoped.sentences.entry(key.clone()).or_default();
            if compare_and_update_category_sentences(local, &remote)? {
                scoped.version.update_sentence_record(key)?;
                changed = true;
            }
        }
    }

    if !changed {
        tracing::info!("No change committed");
        return Ok(());
    }

    scoped.version.step_patch()?;
    generate_bundle(ctx, &scoped)?;

    let version = scoped.version.bundle_version.clone();
    ctx.git.add_all_commit(
        &ctx.config.core_workdir,
        &format!("build: v{version}"),
        &signature,
    )?;
    ctx.git.annotated_tag(
        &ctx.config.core_workdir,
        &format!("v{version}"),
        &format!("release v{version}"),
        &signature,
    )?;
    ctx.git
        .push_commits_and_tags(&ctx.config.core_workdir, &auth)?;

    scoped.sentence_count = total;
    *state = scoped;
    Ok(())
}

async fn fetch_remote_data(
    ctx: &AppContext,
) -> Result<(
    CategoryUnitCollection,
    BTreeMap<String, BundleSentenceCollection>,
    usize,
)> {
    let categories = ctx.db.fetch_categories().await?;
    let sentences = ctx.db.fetch_sentences().await?;
    let total = sentences.len();

    Ok((
        CategoryUnitCollection::import_from(categories),
        categorize_sentences(sentences),
        total,
    ))
}

fn categorize_sentences(sentences: Vec<Sentence>) -> BTreeMap<String, BundleSentenceCollection> {
    let mut result = BTreeMap::new();

    for sentence in sentences {
        result
            .entry(sentence.r#type.clone())
            .or_insert_with(Vec::new)
            .push(BundleSentence::from(sentence));
    }

    result
}

fn generate_bundle(ctx: &AppContext, state: &TaskState) -> Result<()> {
    let fs = &ctx.bundle_fs;
    fs.join("sentences")?.create_dir_all()?;

    tracing::info!("Write version lockfile");
    write_pretty_json(&fs.join("version.json")?, &state.version)?;

    tracing::info!("Write categories data");
    write_pretty_json(&fs.join("categories.json")?, &state.categories)?;

    tracing::info!("Write sentences data");
    for (key, sentences) in &state.sentences {
        write_pretty_json(&fs.join(format!("sentences/{key}.json"))?, sentences)?;
    }

    Ok(())
}
