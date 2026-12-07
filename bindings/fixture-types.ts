import type { Category, Categories, Sentence, Sentences, VersionData } from './typescript/bundle'
import categories from '../crates/bundle-schema/tests/fixtures/categories.json'
import sentences from '../crates/bundle-schema/tests/fixtures/a.json'
import version from '../crates/bundle-schema/tests/fixtures/version.json'

const validatedCategories: Categories = categories
const validatedSentences: Sentences = sentences
const validatedVersion: VersionData = version
const category: Category = validatedCategories[0]!
const sentence: Sentence = { ...validatedSentences[0]!, from_who: null }
// @ts-expect-error timestamp is not nullable
const invalidTimestamp: VersionData = { ...validatedVersion, updated_at: null }
// @ts-expect-error from_who is required
const invalidSentence: Sentence = { id: 1, uuid: '', hitokoto: 'text', type: 'a', from: '', creator: '', creator_uid: 0, reviewer: 0, commit_from: '', created_at: '0', length: 4 }
