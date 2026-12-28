//! What the two checks that search read of the corpus (doc-writer-door spec 6.6): the words that tell a text apart,
//! for the short question `search-again` asks, and the share of its 8-word runs another document already holds, for
//! `near-copy`. Words and runs, never meaning: a copy is found, the same idea in other words is left to the search.
//!
//! A question of the whole added text takes 26 s and more; its 12 most distinctive words take 0.15 s
//! (`plans/261127-1003-h2-step2-core-write-door/reports/planner-261227-1650-door-trials.md`, section 3).

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use super::changes::in_locate_corpus;
use crate::doc_checks::DocTree;

/// How many words the question of `search-again` holds.
pub const QUERY_WORDS: usize = 12;
/// How long a run of words is for `near-copy`.
pub const RUN_WORDS: usize = 8;
/// Words shorter than this tell nothing apart.
const WORD_MIN_CHARS: usize = 3;

/// The words of a text, lower-cased: runs of letters and digits of at least three characters.
pub fn words_of(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= WORD_MIN_CHARS)
        .map(str::to_lowercase)
        .collect()
}

fn hash_of(word: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    word.hash(&mut hasher);
    hasher.finish()
}

/// The hash of each run of [`RUN_WORDS`] consecutive words.
fn run_hashes(words: &[u64]) -> impl Iterator<Item = u64> + '_ {
    words.windows(RUN_WORDS).map(|run| {
        run.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, w| {
            (h ^ w).wrapping_mul(0x0100_0000_01b3)
        })
    })
}

/// The share of one document's runs of a changed text, as hits over the changed text's runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Share {
    pub hits: usize,
    pub total: usize,
}

impl Share {
    /// Half or more of the runs.
    pub fn is_copy(&self) -> bool {
        self.total > 0 && self.hits * 2 >= self.total
    }

    pub fn percent(&self) -> usize {
        (self.hits * 100).checked_div(self.total).unwrap_or(0)
    }
}

struct Doc {
    path: String,
    words: Vec<u64>,
}

/// The documents of the locate corpus, read once: the words of each as hashes, and in how many documents each word
/// stands.
pub struct Corpus {
    docs: Vec<Doc>,
    frequency: HashMap<u64, usize>,
}

impl Corpus {
    /// Reads every document of the locate corpus the tree lists; one that cannot be read is left out.
    pub fn read(tree: &dyn DocTree) -> Corpus {
        let mut docs = Vec::new();
        let mut frequency: HashMap<u64, usize> = HashMap::new();
        for path in tree.files() {
            if !in_locate_corpus(&path) {
                continue;
            }
            let Ok(text) = tree.read(&path) else {
                continue;
            };
            let words: Vec<u64> = words_of(&text).iter().map(|w| hash_of(w)).collect();
            let distinct: HashSet<u64> = words.iter().copied().collect();
            for word in distinct {
                *frequency.entry(word).or_default() += 1;
            }
            docs.push(Doc { path, words });
        }
        Corpus { docs, frequency }
    }

    /// The [`QUERY_WORDS`] rarest words of the text that stand in at least 2 and at most a tenth of the documents,
    /// in the order of the text. Fewer when the text has fewer.
    pub fn distinctive(&self, text: &str) -> Vec<String> {
        let ceiling = (self.docs.len() / 10).max(2);
        let mut seen: HashSet<String> = HashSet::new();
        let mut candidates: Vec<(usize, usize, String)> = Vec::new();
        for (at, word) in words_of(text).into_iter().enumerate() {
            if !seen.insert(word.clone()) {
                continue;
            }
            let held = self.frequency.get(&hash_of(&word)).copied().unwrap_or(0);
            if (2..=ceiling).contains(&held) {
                candidates.push((held, at, word));
            }
        }
        candidates.sort();
        candidates.truncate(QUERY_WORDS);
        candidates.sort_by_key(|(_, at, _)| *at);
        candidates.into_iter().map(|(_, _, word)| word).collect()
    }

    /// The runs of a text, to compare with a document.
    pub fn runs_of(text: &str) -> HashSet<u64> {
        let words: Vec<u64> = words_of(text).iter().map(|w| hash_of(w)).collect();
        run_hashes(&words).collect()
    }

    /// Every document but `own` with the share of `runs` it holds, the largest share first; those that hold none
    /// are left out.
    pub fn shares(
        &self,
        runs: &HashSet<u64>,
        own: &str,
        mut more_time: impl FnMut() -> bool,
    ) -> Option<Vec<(String, Share)>> {
        let mut found = Vec::new();
        for (n, doc) in self.docs.iter().enumerate() {
            if n % 64 == 0 && !more_time() {
                return None;
            }
            if doc.path == own {
                continue;
            }
            let held: HashSet<u64> = run_hashes(&doc.words)
                .filter(|h| runs.contains(h))
                .collect();
            if !held.is_empty() {
                found.push((
                    doc.path.clone(),
                    Share {
                        hits: held.len(),
                        total: runs.len(),
                    },
                ));
            }
        }
        found.sort_by(|a, b| b.1.hits.cmp(&a.1.hits).then_with(|| a.0.cmp(&b.0)));
        Some(found)
    }
}
