use std::collections::BTreeMap;

use hitokoto_bundle_schema::v1::Sentences;

use crate::{
    bundle::{
        diff::{compare_and_update_categories, compare_and_update_category_sentences},
        io,
        state::BundleState,
        version,
    },
    ctx::AppContext,
    error::Result,
    git::{GitAuth, GitSignature},
};

pub async fn run_once(ctx: &AppContext, no_push: bool, now: i64) -> Result<bool> {
    let auth = GitAuth::from(&ctx.config.git);
    let signature = GitSignature::from(&ctx.config.git);
    let workdir = &ctx.config.core.workdir;
    let branch = &ctx.config.git.branch;
    ctx.git.sync(workdir, branch, &auth).await?;
    let mut state = BundleState::load(&ctx.bundle_fs)?;
    let snapshot = ctx.db.snapshot().await?;
    let mut remote = BTreeMap::<String, Sentences>::new();
    for sentence in snapshot.sentences {
        remote
            .entry(sentence.r#type.clone())
            .or_default()
            .push(sentence);
    }
    let categories_changed =
        compare_and_update_categories(&mut state.categories, &snapshot.categories);
    if categories_changed {
        version::update_categories_record(&mut state.version, &state.categories, now);
    }
    // Compare every active category (including those now empty) and orphan remote type.
    for category in &state.categories {
        remote.entry(category.key.clone()).or_default();
    }
    let mut changed = categories_changed;
    // Do not remove old files when their category disappears.
    state.sentences.retain(|key, _| remote.contains_key(key));
    for (key, remote_sentences) in remote {
        if !state.sentences.contains_key(&key) {
            let path = io::resolve_bundle_path(&ctx.bundle_fs, &format!("./sentences/{key}.json"))?;
            let local = if path.exists().map_err(crate::bundle::BundleError::from)? {
                io::read_json(&path)?
            } else {
                Vec::new()
            };
            state.sentences.insert(key.clone(), local);
        }
        let local = state
            .sentences
            .get_mut(&key)
            .expect("inserted category above");
        if compare_and_update_category_sentences(local, &remote_sentences) {
            version::update_sentence_record(&mut state.version, &key, now);
            changed = true;
        }
    }
    if !changed {
        tracing::info!("No change committed");
        return Ok(false);
    }
    version::step_patch(&mut state.version)?;
    state.version.protocol_version = "1.0.1".into();
    state.write_physical(&ctx.bundle_fs, workdir)?;
    if !no_push {
        ctx.git
            .release(
                workdir,
                branch,
                &state.version.bundle_version,
                &signature,
                &auth,
            )
            .await?;
    }
    tracing::info!(version = %state.version.bundle_version, shadow = no_push, "Bundle generated");
    Ok(true)
}
