//! The closed-class function-word lexicon — a [`Lexicon`] adapter.
//!
//! This crate encodes the project's founding insight: English's closed-class
//! words (articles, prepositions, conjunctions, pronouns, auxiliaries,
//! determiners) form a finite, enumerable set that behaves like
//! programming-language keywords. They are stored in a compile-time perfect-hash
//! map and looked up case-insensitively.
//!
//! [`ClosedClassLexicon`] classifies a word as a [`PosClass::Function`] if it is
//! in the set, a [`PosClass::Number`] if it is numeric, and otherwise leaves it
//! as undifferentiated [`PosClass::Content`]. The proper-noun heuristic is a
//! context-dependent refinement applied by `colorful_core::LexicalAnnotator`,
//! not here.
//!
//! [`SeedOpenClassLexicon`] is a Goalpost 2 adapter that layers a tiny
//! deterministic noun/verb/adjective/adverb seed table behind the same
//! [`Lexicon`] port.
//!
//! [`ContextualOpenClassAnnotator`] composes that lookup with local sentence
//! context for a small ambiguous set. The shipped CLI, LSP, and IR surfaces use
//! it by default to prove the open-class contract without committing to a full
//! dictionary.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use colorful_core::{
    numeric_prefix_len, Annotator, FunctionKind, LexicalAnnotator, Lexicon, Node, OpenClassKind,
    PassIdentity, PosClass, Span, SyntacticRole, SyntacticSpan,
};
use colorful_core::{Token, Tree};
use phf::phf_map;

/// The closed-class word set. Each word is assigned to exactly one
/// [`FunctionKind`]; genuinely ambiguous words (for example `that`, which can be
/// a determiner, pronoun, or conjunction) are assigned their most common role.
/// That coarseness is a known `v0` limitation, recorded in the lexicon topic.
static FUNCTION_WORDS: phf::Map<&'static str, FunctionKind> = phf_map! {
    // Articles
    "a" => FunctionKind::Article,
    "an" => FunctionKind::Article,
    "the" => FunctionKind::Article,

    // Determiners (incl. possessive determiners and quantifiers)
    "this" => FunctionKind::Determiner,
    "that" => FunctionKind::Determiner,
    "these" => FunctionKind::Determiner,
    "those" => FunctionKind::Determiner,
    "each" => FunctionKind::Determiner,
    "every" => FunctionKind::Determiner,
    "either" => FunctionKind::Determiner,
    "neither" => FunctionKind::Determiner,
    "all" => FunctionKind::Determiner,
    "any" => FunctionKind::Determiner,
    "some" => FunctionKind::Determiner,
    "no" => FunctionKind::Determiner,
    "both" => FunctionKind::Determiner,
    "few" => FunctionKind::Determiner,
    "more" => FunctionKind::Determiner,
    "most" => FunctionKind::Determiner,
    "much" => FunctionKind::Determiner,
    "many" => FunctionKind::Determiner,
    "several" => FunctionKind::Determiner,
    "such" => FunctionKind::Determiner,
    "another" => FunctionKind::Determiner,
    "enough" => FunctionKind::Determiner,
    "less" => FunctionKind::Determiner,
    "little" => FunctionKind::Determiner,
    "same" => FunctionKind::Determiner,
    "what" => FunctionKind::Determiner,
    "which" => FunctionKind::Determiner,
    "whose" => FunctionKind::Determiner,
    "whatever" => FunctionKind::Determiner,
    "whichever" => FunctionKind::Determiner,
    "my" => FunctionKind::Determiner,
    "your" => FunctionKind::Determiner,
    "his" => FunctionKind::Determiner,
    "her" => FunctionKind::Determiner,
    "its" => FunctionKind::Determiner,
    "our" => FunctionKind::Determiner,
    "their" => FunctionKind::Determiner,

    // Pronouns
    "i" => FunctionKind::Pronoun,
    "you" => FunctionKind::Pronoun,
    "he" => FunctionKind::Pronoun,
    "she" => FunctionKind::Pronoun,
    "it" => FunctionKind::Pronoun,
    "we" => FunctionKind::Pronoun,
    "they" => FunctionKind::Pronoun,
    "me" => FunctionKind::Pronoun,
    "him" => FunctionKind::Pronoun,
    "us" => FunctionKind::Pronoun,
    "them" => FunctionKind::Pronoun,
    "mine" => FunctionKind::Pronoun,
    "yours" => FunctionKind::Pronoun,
    "hers" => FunctionKind::Pronoun,
    "ours" => FunctionKind::Pronoun,
    "theirs" => FunctionKind::Pronoun,
    "myself" => FunctionKind::Pronoun,
    "yourself" => FunctionKind::Pronoun,
    "himself" => FunctionKind::Pronoun,
    "herself" => FunctionKind::Pronoun,
    "itself" => FunctionKind::Pronoun,
    "ourselves" => FunctionKind::Pronoun,
    "yourselves" => FunctionKind::Pronoun,
    "themselves" => FunctionKind::Pronoun,
    "who" => FunctionKind::Pronoun,
    "whom" => FunctionKind::Pronoun,
    "whoever" => FunctionKind::Pronoun,
    "whomever" => FunctionKind::Pronoun,
    "someone" => FunctionKind::Pronoun,
    "somebody" => FunctionKind::Pronoun,
    "something" => FunctionKind::Pronoun,
    "anyone" => FunctionKind::Pronoun,
    "anybody" => FunctionKind::Pronoun,
    "anything" => FunctionKind::Pronoun,
    "everyone" => FunctionKind::Pronoun,
    "everybody" => FunctionKind::Pronoun,
    "everything" => FunctionKind::Pronoun,
    "nobody" => FunctionKind::Pronoun,
    "nothing" => FunctionKind::Pronoun,
    "none" => FunctionKind::Pronoun,
    "one" => FunctionKind::Pronoun,
    "oneself" => FunctionKind::Pronoun,

    // Prepositions
    "of" => FunctionKind::Preposition,
    "in" => FunctionKind::Preposition,
    "on" => FunctionKind::Preposition,
    "at" => FunctionKind::Preposition,
    "by" => FunctionKind::Preposition,
    "for" => FunctionKind::Preposition,
    "with" => FunctionKind::Preposition,
    "about" => FunctionKind::Preposition,
    "against" => FunctionKind::Preposition,
    "between" => FunctionKind::Preposition,
    "into" => FunctionKind::Preposition,
    "through" => FunctionKind::Preposition,
    "during" => FunctionKind::Preposition,
    "above" => FunctionKind::Preposition,
    "below" => FunctionKind::Preposition,
    "to" => FunctionKind::Preposition,
    "from" => FunctionKind::Preposition,
    "up" => FunctionKind::Preposition,
    "down" => FunctionKind::Preposition,
    "over" => FunctionKind::Preposition,
    "under" => FunctionKind::Preposition,
    "out" => FunctionKind::Preposition,
    "off" => FunctionKind::Preposition,
    "near" => FunctionKind::Preposition,
    "within" => FunctionKind::Preposition,
    "without" => FunctionKind::Preposition,
    "upon" => FunctionKind::Preposition,
    "onto" => FunctionKind::Preposition,
    "toward" => FunctionKind::Preposition,
    "towards" => FunctionKind::Preposition,
    "among" => FunctionKind::Preposition,
    "across" => FunctionKind::Preposition,
    "behind" => FunctionKind::Preposition,
    "beyond" => FunctionKind::Preposition,
    "beside" => FunctionKind::Preposition,
    "besides" => FunctionKind::Preposition,
    "despite" => FunctionKind::Preposition,
    "except" => FunctionKind::Preposition,
    "inside" => FunctionKind::Preposition,
    "outside" => FunctionKind::Preposition,
    "per" => FunctionKind::Preposition,
    "since" => FunctionKind::Preposition,
    "till" => FunctionKind::Preposition,
    "until" => FunctionKind::Preposition,
    "unto" => FunctionKind::Preposition,
    "via" => FunctionKind::Preposition,
    "amid" => FunctionKind::Preposition,
    "around" => FunctionKind::Preposition,
    "atop" => FunctionKind::Preposition,
    "before" => FunctionKind::Preposition,
    "after" => FunctionKind::Preposition,
    "underneath" => FunctionKind::Preposition,
    "throughout" => FunctionKind::Preposition,
    "regarding" => FunctionKind::Preposition,
    "concerning" => FunctionKind::Preposition,

    // Conjunctions
    "and" => FunctionKind::Conjunction,
    "but" => FunctionKind::Conjunction,
    "or" => FunctionKind::Conjunction,
    "nor" => FunctionKind::Conjunction,
    "so" => FunctionKind::Conjunction,
    "yet" => FunctionKind::Conjunction,
    "because" => FunctionKind::Conjunction,
    "although" => FunctionKind::Conjunction,
    "though" => FunctionKind::Conjunction,
    "while" => FunctionKind::Conjunction,
    "whereas" => FunctionKind::Conjunction,
    "if" => FunctionKind::Conjunction,
    "unless" => FunctionKind::Conjunction,
    "whether" => FunctionKind::Conjunction,
    "as" => FunctionKind::Conjunction,
    "lest" => FunctionKind::Conjunction,
    "whilst" => FunctionKind::Conjunction,
    "once" => FunctionKind::Conjunction,
    "when" => FunctionKind::Conjunction,
    "whenever" => FunctionKind::Conjunction,
    "where" => FunctionKind::Conjunction,
    "wherever" => FunctionKind::Conjunction,
    "than" => FunctionKind::Conjunction,

    // Auxiliaries (incl. modals and semi-modals)
    "be" => FunctionKind::Auxiliary,
    "am" => FunctionKind::Auxiliary,
    "is" => FunctionKind::Auxiliary,
    "are" => FunctionKind::Auxiliary,
    "was" => FunctionKind::Auxiliary,
    "were" => FunctionKind::Auxiliary,
    "been" => FunctionKind::Auxiliary,
    "being" => FunctionKind::Auxiliary,
    "have" => FunctionKind::Auxiliary,
    "has" => FunctionKind::Auxiliary,
    "had" => FunctionKind::Auxiliary,
    "having" => FunctionKind::Auxiliary,
    "do" => FunctionKind::Auxiliary,
    "does" => FunctionKind::Auxiliary,
    "did" => FunctionKind::Auxiliary,
    "doing" => FunctionKind::Auxiliary,
    "done" => FunctionKind::Auxiliary,
    "will" => FunctionKind::Auxiliary,
    "would" => FunctionKind::Auxiliary,
    "shall" => FunctionKind::Auxiliary,
    "should" => FunctionKind::Auxiliary,
    "can" => FunctionKind::Auxiliary,
    "could" => FunctionKind::Auxiliary,
    "may" => FunctionKind::Auxiliary,
    "might" => FunctionKind::Auxiliary,
    "must" => FunctionKind::Auxiliary,
    "ought" => FunctionKind::Auxiliary,
    "need" => FunctionKind::Auxiliary,
    "dare" => FunctionKind::Auxiliary,
    "used" => FunctionKind::Auxiliary,

    // Negators
    "not" => FunctionKind::Negator,
    "never" => FunctionKind::Negator,

    // Negative contractions (auxiliary + n't). Keys are lowercase with a
    // straight apostrophe; lookup normalizes a typographic apostrophe to match.
    "don't" => FunctionKind::Auxiliary,
    "doesn't" => FunctionKind::Auxiliary,
    "didn't" => FunctionKind::Auxiliary,
    "isn't" => FunctionKind::Auxiliary,
    "aren't" => FunctionKind::Auxiliary,
    "wasn't" => FunctionKind::Auxiliary,
    "weren't" => FunctionKind::Auxiliary,
    "haven't" => FunctionKind::Auxiliary,
    "hasn't" => FunctionKind::Auxiliary,
    "hadn't" => FunctionKind::Auxiliary,
    "won't" => FunctionKind::Auxiliary,
    "wouldn't" => FunctionKind::Auxiliary,
    "can't" => FunctionKind::Auxiliary,
    "cannot" => FunctionKind::Auxiliary,
    "couldn't" => FunctionKind::Auxiliary,
    "shouldn't" => FunctionKind::Auxiliary,
    "mustn't" => FunctionKind::Auxiliary,
    "mightn't" => FunctionKind::Auxiliary,
    "shan't" => FunctionKind::Auxiliary,
    "needn't" => FunctionKind::Auxiliary,
    "ain't" => FunctionKind::Auxiliary,

    // Pronoun + auxiliary contractions
    "i'm" => FunctionKind::Pronoun,
    "you're" => FunctionKind::Pronoun,
    "we're" => FunctionKind::Pronoun,
    "they're" => FunctionKind::Pronoun,
    "he's" => FunctionKind::Pronoun,
    "she's" => FunctionKind::Pronoun,
    "it's" => FunctionKind::Pronoun,
    "that's" => FunctionKind::Pronoun,
    "there's" => FunctionKind::Pronoun,
    "who's" => FunctionKind::Pronoun,
    "i've" => FunctionKind::Pronoun,
    "you've" => FunctionKind::Pronoun,
    "we've" => FunctionKind::Pronoun,
    "they've" => FunctionKind::Pronoun,
    "i'll" => FunctionKind::Pronoun,
    "you'll" => FunctionKind::Pronoun,
    "we'll" => FunctionKind::Pronoun,
    "they'll" => FunctionKind::Pronoun,
    "he'll" => FunctionKind::Pronoun,
    "she'll" => FunctionKind::Pronoun,
    "it'll" => FunctionKind::Pronoun,
    "i'd" => FunctionKind::Pronoun,
    "you'd" => FunctionKind::Pronoun,
    "he'd" => FunctionKind::Pronoun,
    "she'd" => FunctionKind::Pronoun,
    "we'd" => FunctionKind::Pronoun,
    "they'd" => FunctionKind::Pronoun,
};

/// Representative, unambiguous open-class entries for the seed lexicon.
///
/// This is deliberately small. It is executable evidence for the Goalpost 2
/// contract, not an attempt at a production dictionary.
static OPEN_CLASS_WORDS: phf::Map<&'static str, OpenClassKind> = phf_map! {
    // Nouns
    "ant" => OpenClassKind::Noun,
    "ants" => OpenClassKind::Noun,
    "apple" => OpenClassKind::Noun,
    "apples" => OpenClassKind::Noun,
    "area" => OpenClassKind::Noun,
    "areas" => OpenClassKind::Noun,
    "arrow" => OpenClassKind::Noun,
    "arrows" => OpenClassKind::Noun,
    "art" => OpenClassKind::Noun,
    "article" => OpenClassKind::Noun,
    "articles" => OpenClassKind::Noun,
    "author" => OpenClassKind::Noun,
    "authors" => OpenClassKind::Noun,
    "bag" => OpenClassKind::Noun,
    "bags" => OpenClassKind::Noun,
    "banana" => OpenClassKind::Noun,
    "bananas" => OpenClassKind::Noun,
    "bed" => OpenClassKind::Noun,
    "beds" => OpenClassKind::Noun,
    "bee" => OpenClassKind::Noun,
    "bees" => OpenClassKind::Noun,
    "bell" => OpenClassKind::Noun,
    "bells" => OpenClassKind::Noun,
    "bike" => OpenClassKind::Noun,
    "bikes" => OpenClassKind::Noun,
    "bird" => OpenClassKind::Noun,
    "birds" => OpenClassKind::Noun,
    "boat" => OpenClassKind::Noun,
    "boats" => OpenClassKind::Noun,
    "body" => OpenClassKind::Noun,
    "bottom" => OpenClassKind::Noun,
    "box" => OpenClassKind::Noun,
    "boxes" => OpenClassKind::Noun,
    "boy" => OpenClassKind::Noun,
    "boys" => OpenClassKind::Noun,
    "bread" => OpenClassKind::Noun,
    "browser" => OpenClassKind::Noun,
    "browsers" => OpenClassKind::Noun,
    "bug" => OpenClassKind::Noun,
    "bugs" => OpenClassKind::Noun,
    "byte" => OpenClassKind::Noun,
    "bytes" => OpenClassKind::Noun,
    "car" => OpenClassKind::Noun,
    "cars" => OpenClassKind::Noun,
    "cat" => OpenClassKind::Noun,
    "cats" => OpenClassKind::Noun,
    "center" => OpenClassKind::Noun,
    "chair" => OpenClassKind::Noun,
    "chairs" => OpenClassKind::Noun,
    "chapter" => OpenClassKind::Noun,
    "chapters" => OpenClassKind::Noun,
    "child" => OpenClassKind::Noun,
    "children" => OpenClassKind::Noun,
    "cities" => OpenClassKind::Noun,
    "city" => OpenClassKind::Noun,
    "client" => OpenClassKind::Noun,
    "clients" => OpenClassKind::Noun,
    "clock" => OpenClassKind::Noun,
    "clocks" => OpenClassKind::Noun,
    "cloud" => OpenClassKind::Noun,
    "clouds" => OpenClassKind::Noun,
    "coffee" => OpenClassKind::Noun,
    "compiler" => OpenClassKind::Noun,
    "compilers" => OpenClassKind::Noun,
    "corner" => OpenClassKind::Noun,
    "corners" => OpenClassKind::Noun,
    "countries" => OpenClassKind::Noun,
    "country" => OpenClassKind::Noun,
    "cow" => OpenClassKind::Noun,
    "cows" => OpenClassKind::Noun,
    "cup" => OpenClassKind::Noun,
    "cups" => OpenClassKind::Noun,
    "data" => OpenClassKind::Noun,
    "day" => OpenClassKind::Noun,
    "days" => OpenClassKind::Noun,
    "death" => OpenClassKind::Noun,
    "deer" => OpenClassKind::Noun,
    "desk" => OpenClassKind::Noun,
    "desks" => OpenClassKind::Noun,
    "detail" => OpenClassKind::Noun,
    "details" => OpenClassKind::Noun,
    "doctor" => OpenClassKind::Noun,
    "doctors" => OpenClassKind::Noun,
    "dog" => OpenClassKind::Noun,
    "dogs" => OpenClassKind::Noun,
    "door" => OpenClassKind::Noun,
    "doors" => OpenClassKind::Noun,
    "ear" => OpenClassKind::Noun,
    "ears" => OpenClassKind::Noun,
    "earth" => OpenClassKind::Noun,
    "edge" => OpenClassKind::Noun,
    "edges" => OpenClassKind::Noun,
    "effect" => OpenClassKind::Noun,
    "effects" => OpenClassKind::Noun,
    "energy" => OpenClassKind::Noun,
    "engine" => OpenClassKind::Noun,
    "engines" => OpenClassKind::Noun,
    "error" => OpenClassKind::Noun,
    "errors" => OpenClassKind::Noun,
    "evening" => OpenClassKind::Noun,
    "example" => OpenClassKind::Noun,
    "examples" => OpenClassKind::Noun,
    "eye" => OpenClassKind::Noun,
    "eyes" => OpenClassKind::Noun,
    "fact" => OpenClassKind::Noun,
    "facts" => OpenClassKind::Noun,
    "families" => OpenClassKind::Noun,
    "family" => OpenClassKind::Noun,
    "fear" => OpenClassKind::Noun,
    "feature" => OpenClassKind::Noun,
    "features" => OpenClassKind::Noun,
    "fire" => OpenClassKind::Noun,
    "fish" => OpenClassKind::Noun,
    "floor" => OpenClassKind::Noun,
    "floors" => OpenClassKind::Noun,
    "flower" => OpenClassKind::Noun,
    "flowers" => OpenClassKind::Noun,
    "food" => OpenClassKind::Noun,
    "forest" => OpenClassKind::Noun,
    "forests" => OpenClassKind::Noun,
    "fork" => OpenClassKind::Noun,
    "fox" => OpenClassKind::Noun,
    "foxes" => OpenClassKind::Noun,
    "friend" => OpenClassKind::Noun,
    "friends" => OpenClassKind::Noun,
    "fruit" => OpenClassKind::Noun,
    "fruits" => OpenClassKind::Noun,
    "future" => OpenClassKind::Noun,
    "girl" => OpenClassKind::Noun,
    "girls" => OpenClassKind::Noun,
    "glass" => OpenClassKind::Noun,
    "goal" => OpenClassKind::Noun,
    "goals" => OpenClassKind::Noun,
    "grammar" => OpenClassKind::Noun,
    "grass" => OpenClassKind::Noun,
    "head" => OpenClassKind::Noun,
    "health" => OpenClassKind::Noun,
    "heart" => OpenClassKind::Noun,
    "history" => OpenClassKind::Noun,
    "home" => OpenClassKind::Noun,
    "homes" => OpenClassKind::Noun,
    "horse" => OpenClassKind::Noun,
    "horses" => OpenClassKind::Noun,
    "hour" => OpenClassKind::Noun,
    "hours" => OpenClassKind::Noun,
    "house" => OpenClassKind::Noun,
    "houses" => OpenClassKind::Noun,
    "idea" => OpenClassKind::Noun,
    "ideas" => OpenClassKind::Noun,
    "issue" => OpenClassKind::Noun,
    "issues" => OpenClassKind::Noun,
    "job" => OpenClassKind::Noun,
    "jobs" => OpenClassKind::Noun,
    "joy" => OpenClassKind::Noun,
    "knife" => OpenClassKind::Noun,
    "lake" => OpenClassKind::Noun,
    "lakes" => OpenClassKind::Noun,
    "language" => OpenClassKind::Noun,
    "languages" => OpenClassKind::Noun,
    "law" => OpenClassKind::Noun,
    "laws" => OpenClassKind::Noun,
    "leaf" => OpenClassKind::Noun,
    "leaves" => OpenClassKind::Noun,
    "letter" => OpenClassKind::Noun,
    "letters" => OpenClassKind::Noun,
    "level" => OpenClassKind::Noun,
    "levels" => OpenClassKind::Noun,
    "life" => OpenClassKind::Noun,
    "lion" => OpenClassKind::Noun,
    "lions" => OpenClassKind::Noun,
    "luck" => OpenClassKind::Noun,
    "man" => OpenClassKind::Noun,
    "math" => OpenClassKind::Noun,
    "men" => OpenClassKind::Noun,
    "mice" => OpenClassKind::Noun,
    "milk" => OpenClassKind::Noun,
    "mind" => OpenClassKind::Noun,
    "minute" => OpenClassKind::Noun,
    "minutes" => OpenClassKind::Noun,
    "module" => OpenClassKind::Noun,
    "modules" => OpenClassKind::Noun,
    "money" => OpenClassKind::Noun,
    "month" => OpenClassKind::Noun,
    "months" => OpenClassKind::Noun,
    "moon" => OpenClassKind::Noun,
    "morning" => OpenClassKind::Noun,
    "mountain" => OpenClassKind::Noun,
    "mountains" => OpenClassKind::Noun,
    "mouse" => OpenClassKind::Noun,
    "mouth" => OpenClassKind::Noun,
    "music" => OpenClassKind::Noun,
    "night" => OpenClassKind::Noun,
    "nights" => OpenClassKind::Noun,
    "noise" => OpenClassKind::Noun,
    "number" => OpenClassKind::Noun,
    "numbers" => OpenClassKind::Noun,
    "ocean" => OpenClassKind::Noun,
    "oceans" => OpenClassKind::Noun,
    "page" => OpenClassKind::Noun,
    "pages" => OpenClassKind::Noun,
    "pain" => OpenClassKind::Noun,
    "paper" => OpenClassKind::Noun,
    "papers" => OpenClassKind::Noun,
    "paragraph" => OpenClassKind::Noun,
    "paragraphs" => OpenClassKind::Noun,
    "parser" => OpenClassKind::Noun,
    "parsers" => OpenClassKind::Noun,
    "pattern" => OpenClassKind::Noun,
    "patterns" => OpenClassKind::Noun,
    "peace" => OpenClassKind::Noun,
    "people" => OpenClassKind::Noun,
    "person" => OpenClassKind::Noun,
    "pig" => OpenClassKind::Noun,
    "pigs" => OpenClassKind::Noun,
    "plane" => OpenClassKind::Noun,
    "planes" => OpenClassKind::Noun,
    "plate" => OpenClassKind::Noun,
    "plates" => OpenClassKind::Noun,
    "power" => OpenClassKind::Noun,
    "price" => OpenClassKind::Noun,
    "problem" => OpenClassKind::Noun,
    "problems" => OpenClassKind::Noun,
    "program" => OpenClassKind::Noun,
    "programs" => OpenClassKind::Noun,
    "prose" => OpenClassKind::Noun,
    "question" => OpenClassKind::Noun,
    "questions" => OpenClassKind::Noun,
    "rabbit" => OpenClassKind::Noun,
    "rabbits" => OpenClassKind::Noun,
    "rain" => OpenClassKind::Noun,
    "reader" => OpenClassKind::Noun,
    "readers" => OpenClassKind::Noun,
    "reason" => OpenClassKind::Noun,
    "reasons" => OpenClassKind::Noun,
    "result" => OpenClassKind::Noun,
    "results" => OpenClassKind::Noun,
    "river" => OpenClassKind::Noun,
    "rivers" => OpenClassKind::Noun,
    "road" => OpenClassKind::Noun,
    "roads" => OpenClassKind::Noun,
    "roof" => OpenClassKind::Noun,
    "roofs" => OpenClassKind::Noun,
    "room" => OpenClassKind::Noun,
    "rule" => OpenClassKind::Noun,
    "rules" => OpenClassKind::Noun,
    "sand" => OpenClassKind::Noun,
    "science" => OpenClassKind::Noun,
    "sea" => OpenClassKind::Noun,
    "seas" => OpenClassKind::Noun,
    "sentence" => OpenClassKind::Noun,
    "sentences" => OpenClassKind::Noun,
    "server" => OpenClassKind::Noun,
    "servers" => OpenClassKind::Noun,
    "shape" => OpenClassKind::Noun,
    "shapes" => OpenClassKind::Noun,
    "sheep" => OpenClassKind::Noun,
    "side" => OpenClassKind::Noun,
    "sides" => OpenClassKind::Noun,
    "silence" => OpenClassKind::Noun,
    "size" => OpenClassKind::Noun,
    "sizes" => OpenClassKind::Noun,
    "sky" => OpenClassKind::Noun,
    "snow" => OpenClassKind::Noun,
    "soil" => OpenClassKind::Noun,
    "song" => OpenClassKind::Noun,
    "songs" => OpenClassKind::Noun,
    "space" => OpenClassKind::Noun,
    "spaces" => OpenClassKind::Noun,
    "span" => OpenClassKind::Noun,
    "spans" => OpenClassKind::Noun,
    "speed" => OpenClassKind::Noun,
    "spoon" => OpenClassKind::Noun,
    "star" => OpenClassKind::Noun,
    "stars" => OpenClassKind::Noun,
    "stone" => OpenClassKind::Noun,
    "stones" => OpenClassKind::Noun,
    "stories" => OpenClassKind::Noun,
    "storm" => OpenClassKind::Noun,
    "storms" => OpenClassKind::Noun,
    "story" => OpenClassKind::Noun,
    "street" => OpenClassKind::Noun,
    "streets" => OpenClassKind::Noun,
    "structure" => OpenClassKind::Noun,
    "structures" => OpenClassKind::Noun,
    "student" => OpenClassKind::Noun,
    "students" => OpenClassKind::Noun,
    "sun" => OpenClassKind::Noun,
    "surface" => OpenClassKind::Noun,
    "surfaces" => OpenClassKind::Noun,
    "syntax" => OpenClassKind::Noun,
    "system" => OpenClassKind::Noun,
    "systems" => OpenClassKind::Noun,
    "table" => OpenClassKind::Noun,
    "tables" => OpenClassKind::Noun,
    "task" => OpenClassKind::Noun,
    "tasks" => OpenClassKind::Noun,
    "tea" => OpenClassKind::Noun,
    "teacher" => OpenClassKind::Noun,
    "teachers" => OpenClassKind::Noun,
    "text" => OpenClassKind::Noun,
    "thing" => OpenClassKind::Noun,
    "things" => OpenClassKind::Noun,
    "tiger" => OpenClassKind::Noun,
    "tigers" => OpenClassKind::Noun,
    "token" => OpenClassKind::Noun,
    "tokens" => OpenClassKind::Noun,
    "tool" => OpenClassKind::Noun,
    "tools" => OpenClassKind::Noun,
    "top" => OpenClassKind::Noun,
    "town" => OpenClassKind::Noun,
    "towns" => OpenClassKind::Noun,
    "train" => OpenClassKind::Noun,
    "trains" => OpenClassKind::Noun,
    "truth" => OpenClassKind::Noun,
    "user" => OpenClassKind::Noun,
    "users" => OpenClassKind::Noun,
    "village" => OpenClassKind::Noun,
    "villages" => OpenClassKind::Noun,
    "voice" => OpenClassKind::Noun,
    "wall" => OpenClassKind::Noun,
    "walls" => OpenClassKind::Noun,
    "war" => OpenClassKind::Noun,
    "way" => OpenClassKind::Noun,
    "ways" => OpenClassKind::Noun,
    "week" => OpenClassKind::Noun,
    "weeks" => OpenClassKind::Noun,
    "weight" => OpenClassKind::Noun,
    "wind" => OpenClassKind::Noun,
    "window" => OpenClassKind::Noun,
    "windows" => OpenClassKind::Noun,
    "wolf" => OpenClassKind::Noun,
    "wolves" => OpenClassKind::Noun,
    "woman" => OpenClassKind::Noun,
    "women" => OpenClassKind::Noun,
    "word" => OpenClassKind::Noun,
    "words" => OpenClassKind::Noun,
    "world" => OpenClassKind::Noun,
    "writer" => OpenClassKind::Noun,
    "writers" => OpenClassKind::Noun,
    "year" => OpenClassKind::Noun,
    "years" => OpenClassKind::Noun,

    // Verbs
    "admire" => OpenClassKind::Verb,
    "analyze" => OpenClassKind::Verb,
    "analyzed" => OpenClassKind::Verb,
    "analyzes" => OpenClassKind::Verb,
    "animate" => OpenClassKind::Verb,
    "approached" => OpenClassKind::Verb,
    "approaches" => OpenClassKind::Verb,
    "approaching" => OpenClassKind::Verb,
    "ask" => OpenClassKind::Verb,
    "asked" => OpenClassKind::Verb,
    "asks" => OpenClassKind::Verb,
    "ate" => OpenClassKind::Verb,
    "became" => OpenClassKind::Verb,
    "become" => OpenClassKind::Verb,
    "began" => OpenClassKind::Verb,
    "begin" => OpenClassKind::Verb,
    "begins" => OpenClassKind::Verb,
    "begun" => OpenClassKind::Verb,
    "believe" => OpenClassKind::Verb,
    "belong" => OpenClassKind::Verb,
    "belonged" => OpenClassKind::Verb,
    "belonging" => OpenClassKind::Verb,
    "belongs" => OpenClassKind::Verb,
    "believed" => OpenClassKind::Verb,
    "believes" => OpenClassKind::Verb,
    "break" => OpenClassKind::Verb,
    "breaks" => OpenClassKind::Verb,
    "bring" => OpenClassKind::Verb,
    "brings" => OpenClassKind::Verb,
    "broke" => OpenClassKind::Verb,
    "broken" => OpenClassKind::Verb,
    "brought" => OpenClassKind::Verb,
    "built" => OpenClassKind::Verb,
    "caress" => OpenClassKind::Verb,
    "carried" => OpenClassKind::Verb,
    "carries" => OpenClassKind::Verb,
    "carry" => OpenClassKind::Verb,
    "catch" => OpenClassKind::Verb,
    "catches" => OpenClassKind::Verb,
    "caught" => OpenClassKind::Verb,
    "changed" => OpenClassKind::Verb,
    "changes" => OpenClassKind::Verb,
    "climb" => OpenClassKind::Verb,
    "climbed" => OpenClassKind::Verb,
    "climbs" => OpenClassKind::Verb,
    "compile" => OpenClassKind::Verb,
    "compiled" => OpenClassKind::Verb,
    "compiles" => OpenClassKind::Verb,
    "connect" => OpenClassKind::Verb,
    "connected" => OpenClassKind::Verb,
    "connects" => OpenClassKind::Verb,
    "continue" => OpenClassKind::Verb,
    "continued" => OpenClassKind::Verb,
    "continues" => OpenClassKind::Verb,
    "create" => OpenClassKind::Verb,
    "created" => OpenClassKind::Verb,
    "creates" => OpenClassKind::Verb,
    "cried" => OpenClassKind::Verb,
    "cries" => OpenClassKind::Verb,
    "cry" => OpenClassKind::Verb,
    "describe" => OpenClassKind::Verb,
    "described" => OpenClassKind::Verb,
    "describes" => OpenClassKind::Verb,
    "die" => OpenClassKind::Verb,
    "died" => OpenClassKind::Verb,
    "dies" => OpenClassKind::Verb,
    "drank" => OpenClassKind::Verb,
    "draw" => OpenClassKind::Verb,
    "drawn" => OpenClassKind::Verb,
    "draws" => OpenClassKind::Verb,
    "drew" => OpenClassKind::Verb,
    "drink" => OpenClassKind::Verb,
    "drinks" => OpenClassKind::Verb,
    "drive" => OpenClassKind::Verb,
    "driven" => OpenClassKind::Verb,
    "drives" => OpenClassKind::Verb,
    "drove" => OpenClassKind::Verb,
    "drunk" => OpenClassKind::Verb,
    "earn" => OpenClassKind::Verb,
    "earned" => OpenClassKind::Verb,
    "earning" => OpenClassKind::Verb,
    "earns" => OpenClassKind::Verb,
    "eat" => OpenClassKind::Verb,
    "eaten" => OpenClassKind::Verb,
    "eats" => OpenClassKind::Verb,
    "doubled" => OpenClassKind::Verb,
    "doubling" => OpenClassKind::Verb,
    "embrace" => OpenClassKind::Verb,
    "expect" => OpenClassKind::Verb,
    "experienced" => OpenClassKind::Verb,
    "experiencing" => OpenClassKind::Verb,
    "happened" => OpenClassKind::Verb,
    "inquired" => OpenClassKind::Verb,
    "lost" => OpenClassKind::Verb,
    "obeyed" => OpenClassKind::Verb,
    "occur" => OpenClassKind::Verb,
    "occurred" => OpenClassKind::Verb,
    "expected" => OpenClassKind::Verb,
    "expects" => OpenClassKind::Verb,
    "explain" => OpenClassKind::Verb,
    "explained" => OpenClassKind::Verb,
    "explains" => OpenClassKind::Verb,
    "fallen" => OpenClassKind::Verb,
    "falls" => OpenClassKind::Verb,
    "feel" => OpenClassKind::Verb,
    "feels" => OpenClassKind::Verb,
    "fell" => OpenClassKind::Verb,
    "felt" => OpenClassKind::Verb,
    "find" => OpenClassKind::Verb,
    "finds" => OpenClassKind::Verb,
    "finish" => OpenClassKind::Verb,
    "finished" => OpenClassKind::Verb,
    "finishes" => OpenClassKind::Verb,
    "fix" => OpenClassKind::Verb,
    "fixed" => OpenClassKind::Verb,
    "fixes" => OpenClassKind::Verb,
    "flew" => OpenClassKind::Verb,
    "flown" => OpenClassKind::Verb,
    "follow" => OpenClassKind::Verb,
    "followed" => OpenClassKind::Verb,
    "follows" => OpenClassKind::Verb,
    "forget" => OpenClassKind::Verb,
    "forgets" => OpenClassKind::Verb,
    "forgot" => OpenClassKind::Verb,
    "forgotten" => OpenClassKind::Verb,
    "found" => OpenClassKind::Verb,
    "gave" => OpenClassKind::Verb,
    "get" => OpenClassKind::Verb,
    "gets" => OpenClassKind::Verb,
    "give" => OpenClassKind::Verb,
    "given" => OpenClassKind::Verb,
    "gives" => OpenClassKind::Verb,
    "glow" => OpenClassKind::Verb,
    "glowed" => OpenClassKind::Verb,
    "glows" => OpenClassKind::Verb,
    "got" => OpenClassKind::Verb,
    "grew" => OpenClassKind::Verb,
    "grow" => OpenClassKind::Verb,
    "grown" => OpenClassKind::Verb,
    "grows" => OpenClassKind::Verb,
    "hate" => OpenClassKind::Verb,
    "hated" => OpenClassKind::Verb,
    "hates" => OpenClassKind::Verb,
    "hear" => OpenClassKind::Verb,
    "heard" => OpenClassKind::Verb,
    "hears" => OpenClassKind::Verb,
    "held" => OpenClassKind::Verb,
    "helps" => OpenClassKind::Verb,
    "hold" => OpenClassKind::Verb,
    "holds" => OpenClassKind::Verb,
    "hoped" => OpenClassKind::Verb,
    "hopes" => OpenClassKind::Verb,
    "jump" => OpenClassKind::Verb,
    "jumped" => OpenClassKind::Verb,
    "jumps" => OpenClassKind::Verb,
    "keep" => OpenClassKind::Verb,
    "keeps" => OpenClassKind::Verb,
    "kept" => OpenClassKind::Verb,
    "knew" => OpenClassKind::Verb,
    "know" => OpenClassKind::Verb,
    "known" => OpenClassKind::Verb,
    "knows" => OpenClassKind::Verb,
    "laugh" => OpenClassKind::Verb,
    "laughed" => OpenClassKind::Verb,
    "laughs" => OpenClassKind::Verb,
    "learn" => OpenClassKind::Verb,
    "learned" => OpenClassKind::Verb,
    "learns" => OpenClassKind::Verb,
    "led" => OpenClassKind::Verb,
    "listen" => OpenClassKind::Verb,
    "listened" => OpenClassKind::Verb,
    "listens" => OpenClassKind::Verb,
    "lived" => OpenClassKind::Verb,
    "lives" => OpenClassKind::Verb,
    "looked" => OpenClassKind::Verb,
    "looks" => OpenClassKind::Verb,
    "loved" => OpenClassKind::Verb,
    "loves" => OpenClassKind::Verb,
    "made" => OpenClassKind::Verb,
    "make" => OpenClassKind::Verb,
    "makes" => OpenClassKind::Verb,
    "move" => OpenClassKind::Verb,
    "moved" => OpenClassKind::Verb,
    "moves" => OpenClassKind::Verb,
    "opened" => OpenClassKind::Verb,
    "opens" => OpenClassKind::Verb,
    "packed" => OpenClassKind::Verb,
    "packs" => OpenClassKind::Verb,
    "painted" => OpenClassKind::Verb,
    "paints" => OpenClassKind::Verb,
    "parse" => OpenClassKind::Verb,
    "parsed" => OpenClassKind::Verb,
    "parses" => OpenClassKind::Verb,
    "played" => OpenClassKind::Verb,
    "plays" => OpenClassKind::Verb,
    "prove" => OpenClassKind::Verb,
    "proved" => OpenClassKind::Verb,
    "proven" => OpenClassKind::Verb,
    "proves" => OpenClassKind::Verb,
    "pull" => OpenClassKind::Verb,
    "pulled" => OpenClassKind::Verb,
    "pulls" => OpenClassKind::Verb,
    "push" => OpenClassKind::Verb,
    "pushed" => OpenClassKind::Verb,
    "passed" => OpenClassKind::Verb,
    "passes" => OpenClassKind::Verb,
    "passing" => OpenClassKind::Verb,
    "pushes" => OpenClassKind::Verb,
    "reached" => OpenClassKind::Verb,
    "repeated" => OpenClassKind::Verb,
    "replied" => OpenClassKind::Verb,
    "resuming" => OpenClassKind::Verb,
    "ran" => OpenClassKind::Verb,
    "reads" => OpenClassKind::Verb,
    "remember" => OpenClassKind::Verb,
    "remembered" => OpenClassKind::Verb,
    "remembers" => OpenClassKind::Verb,
    "render" => OpenClassKind::Verb,
    "rendered" => OpenClassKind::Verb,
    "renders" => OpenClassKind::Verb,
    "ridden" => OpenClassKind::Verb,
    "ride" => OpenClassKind::Verb,
    "rides" => OpenClassKind::Verb,
    "risen" => OpenClassKind::Verb,
    "rises" => OpenClassKind::Verb,
    "rode" => OpenClassKind::Verb,
    "rose" => OpenClassKind::Verb,
    "rounded" => OpenClassKind::Verb,
    "rounding" => OpenClassKind::Verb,
    "sprang" => OpenClassKind::Verb,
    "runs" => OpenClassKind::Verb,
    "sang" => OpenClassKind::Verb,
    "sat" => OpenClassKind::Verb,
    "saw" => OpenClassKind::Verb,
    "see" => OpenClassKind::Verb,
    "seem" => OpenClassKind::Verb,
    "seemed" => OpenClassKind::Verb,
    "seems" => OpenClassKind::Verb,
    "seen" => OpenClassKind::Verb,
    "sees" => OpenClassKind::Verb,
    "send" => OpenClassKind::Verb,
    "sends" => OpenClassKind::Verb,
    "sent" => OpenClassKind::Verb,
    "shimmer" => OpenClassKind::Verb,
    "shimmered" => OpenClassKind::Verb,
    "shimmers" => OpenClassKind::Verb,
    "shipped" => OpenClassKind::Verb,
    "ships" => OpenClassKind::Verb,
    "show" => OpenClassKind::Verb,
    "showed" => OpenClassKind::Verb,
    "shown" => OpenClassKind::Verb,
    "shows" => OpenClassKind::Verb,
    "signaled" => OpenClassKind::Verb,
    "signaling" => OpenClassKind::Verb,
    "signalled" => OpenClassKind::Verb,
    "signalling" => OpenClassKind::Verb,
    "sing" => OpenClassKind::Verb,
    "sings" => OpenClassKind::Verb,
    "sit" => OpenClassKind::Verb,
    "sits" => OpenClassKind::Verb,
    "sleep" => OpenClassKind::Verb,
    "sleeps" => OpenClassKind::Verb,
    "slept" => OpenClassKind::Verb,
    "smiled" => OpenClassKind::Verb,
    "smiles" => OpenClassKind::Verb,
    "solve" => OpenClassKind::Verb,
    "solved" => OpenClassKind::Verb,
    "solves" => OpenClassKind::Verb,
    "sparkle" => OpenClassKind::Verb,
    "sparkled" => OpenClassKind::Verb,
    "sparkles" => OpenClassKind::Verb,
    "speak" => OpenClassKind::Verb,
    "speaks" => OpenClassKind::Verb,
    "spoke" => OpenClassKind::Verb,
    "spoken" => OpenClassKind::Verb,
    "stand" => OpenClassKind::Verb,
    "stands" => OpenClassKind::Verb,
    "stayed" => OpenClassKind::Verb,
    "stays" => OpenClassKind::Verb,
    "stood" => OpenClassKind::Verb,
    "stopped" => OpenClassKind::Verb,
    "stops" => OpenClassKind::Verb,
    "submit" => OpenClassKind::Verb,
    "sung" => OpenClassKind::Verb,
    "swam" => OpenClassKind::Verb,
    "swim" => OpenClassKind::Verb,
    "swims" => OpenClassKind::Verb,
    "swum" => OpenClassKind::Verb,
    "take" => OpenClassKind::Verb,
    "taken" => OpenClassKind::Verb,
    "takes" => OpenClassKind::Verb,
    "talk" => OpenClassKind::Verb,
    "talked" => OpenClassKind::Verb,
    "talks" => OpenClassKind::Verb,
    "taught" => OpenClassKind::Verb,
    "teach" => OpenClassKind::Verb,
    "teaches" => OpenClassKind::Verb,
    "tell" => OpenClassKind::Verb,
    "tells" => OpenClassKind::Verb,
    "tested" => OpenClassKind::Verb,
    "tests" => OpenClassKind::Verb,
    "think" => OpenClassKind::Verb,
    "thinks" => OpenClassKind::Verb,
    "threw" => OpenClassKind::Verb,
    "throw" => OpenClassKind::Verb,
    "thrown" => OpenClassKind::Verb,
    "throws" => OpenClassKind::Verb,
    "told" => OpenClassKind::Verb,
    "took" => OpenClassKind::Verb,
    "travel" => OpenClassKind::Verb,
    "traveled" => OpenClassKind::Verb,
    "travels" => OpenClassKind::Verb,
    "tried" => OpenClassKind::Verb,
    "tries" => OpenClassKind::Verb,
    "try" => OpenClassKind::Verb,
    "turned" => OpenClassKind::Verb,
    "turns" => OpenClassKind::Verb,
    "twinkle" => OpenClassKind::Verb,
    "understand" => OpenClassKind::Verb,
    "understands" => OpenClassKind::Verb,
    "understood" => OpenClassKind::Verb,
    "verified" => OpenClassKind::Verb,
    "verifies" => OpenClassKind::Verb,
    "verify" => OpenClassKind::Verb,
    "wait" => OpenClassKind::Verb,
    "waited" => OpenClassKind::Verb,
    "waits" => OpenClassKind::Verb,
    "wake" => OpenClassKind::Verb,
    "wakes" => OpenClassKind::Verb,
    "walked" => OpenClassKind::Verb,
    "walks" => OpenClassKind::Verb,
    "want" => OpenClassKind::Verb,
    "wanted" => OpenClassKind::Verb,
    "wants" => OpenClassKind::Verb,
    "watched" => OpenClassKind::Verb,
    "watches" => OpenClassKind::Verb,
    "woke" => OpenClassKind::Verb,
    "woken" => OpenClassKind::Verb,
    "worked" => OpenClassKind::Verb,
    "works" => OpenClassKind::Verb,
    "write" => OpenClassKind::Verb,
    "writes" => OpenClassKind::Verb,
    "written" => OpenClassKind::Verb,
    "wrote" => OpenClassKind::Verb,

    // Adjectives
    "afraid" => OpenClassKind::Adjective,
    "alive" => OpenClassKind::Adjective,
    "ancient" => OpenClassKind::Adjective,
    "angry" => OpenClassKind::Adjective,
    "asleep" => OpenClassKind::Adjective,
    "awake" => OpenClassKind::Adjective,
    "bad" => OpenClassKind::Adjective,
    "beautiful" => OpenClassKind::Adjective,
    "big" => OpenClassKind::Adjective,
    "bitter" => OpenClassKind::Adjective,
    "black" => OpenClassKind::Adjective,
    "blue" => OpenClassKind::Adjective,
    "brave" => OpenClassKind::Adjective,
    "bright" => OpenClassKind::Adjective,
    "brown" => OpenClassKind::Adjective,
    "busy" => OpenClassKind::Adjective,
    "calm" => OpenClassKind::Adjective,
    "careful" => OpenClassKind::Adjective,
    "certain" => OpenClassKind::Adjective,
    "clean" => OpenClassKind::Adjective,
    "clear" => OpenClassKind::Adjective,
    "clever" => OpenClassKind::Adjective,
    "cold" => OpenClassKind::Adjective,
    "common" => OpenClassKind::Adjective,
    "complex" => OpenClassKind::Adjective,
    "cool" => OpenClassKind::Adjective,
    "cruel" => OpenClassKind::Adjective,
    "daily" => OpenClassKind::Adjective,
    "dangerous" => OpenClassKind::Adjective,
    "dark" => OpenClassKind::Adjective,
    "dead" => OpenClassKind::Adjective,
    "deep" => OpenClassKind::Adjective,
    "deterministic" => OpenClassKind::Adjective,
    "different" => OpenClassKind::Adjective,
    "difficult" => OpenClassKind::Adjective,
    "dirty" => OpenClassKind::Adjective,
    "dry" => OpenClassKind::Adjective,
    "dull" => OpenClassKind::Adjective,
    "dynamic" => OpenClassKind::Adjective,
    "early" => OpenClassKind::Adjective,
    "easy" => OpenClassKind::Adjective,
    "empty" => OpenClassKind::Adjective,
    "entire" => OpenClassKind::Adjective,
    "exact" => OpenClassKind::Adjective,
    "fake" => OpenClassKind::Adjective,
    "false" => OpenClassKind::Adjective,
    "familiar" => OpenClassKind::Adjective,
    "fine" => OpenClassKind::Adjective,
    "free" => OpenClassKind::Adjective,
    "fresh" => OpenClassKind::Adjective,
    "friendly" => OpenClassKind::Adjective,
    "full" => OpenClassKind::Adjective,
    "general" => OpenClassKind::Adjective,
    "global" => OpenClassKind::Adjective,
    "good" => OpenClassKind::Adjective,
    "gray" => OpenClassKind::Adjective,
    "great" => OpenClassKind::Adjective,
    "green" => OpenClassKind::Adjective,
    "grey" => OpenClassKind::Adjective,
    "happy" => OpenClassKind::Adjective,
    "hard" => OpenClassKind::Adjective,
    "heavy" => OpenClassKind::Adjective,
    "high" => OpenClassKind::Adjective,
    "hot" => OpenClassKind::Adjective,
    "huge" => OpenClassKind::Adjective,
    "important" => OpenClassKind::Adjective,
    "impossible" => OpenClassKind::Adjective,
    "large" => OpenClassKind::Adjective,
    "lazy" => OpenClassKind::Adjective,
    "local" => OpenClassKind::Adjective,
    "lonely" => OpenClassKind::Adjective,
    "long" => OpenClassKind::Adjective,
    "loud" => OpenClassKind::Adjective,
    "lovely" => OpenClassKind::Adjective,
    "low" => OpenClassKind::Adjective,
    "main" => OpenClassKind::Adjective,
    "major" => OpenClassKind::Adjective,
    "minor" => OpenClassKind::Adjective,
    "modern" => OpenClassKind::Adjective,
    "monthly" => OpenClassKind::Adjective,
    "narrow" => OpenClassKind::Adjective,
    "necessary" => OpenClassKind::Adjective,
    "new" => OpenClassKind::Adjective,
    "normal" => OpenClassKind::Adjective,
    "old" => OpenClassKind::Adjective,
    "orange" => OpenClassKind::Adjective,
    "particular" => OpenClassKind::Adjective,
    "pink" => OpenClassKind::Adjective,
    "plain" => OpenClassKind::Adjective,
    "poor" => OpenClassKind::Adjective,
    "possible" => OpenClassKind::Adjective,
    "pretty" => OpenClassKind::Adjective,
    "private" => OpenClassKind::Adjective,
    "proud" => OpenClassKind::Adjective,
    "public" => OpenClassKind::Adjective,
    "pure" => OpenClassKind::Adjective,
    "purple" => OpenClassKind::Adjective,
    "quick" => OpenClassKind::Adjective,
    "quiet" => OpenClassKind::Adjective,
    "rare" => OpenClassKind::Adjective,
    "ready" => OpenClassKind::Adjective,
    "real" => OpenClassKind::Adjective,
    "red" => OpenClassKind::Adjective,
    "rich" => OpenClassKind::Adjective,
    "rough" => OpenClassKind::Adjective,
    "sad" => OpenClassKind::Adjective,
    "safe" => OpenClassKind::Adjective,
    "salty" => OpenClassKind::Adjective,
    "shallow" => OpenClassKind::Adjective,
    "sharp" => OpenClassKind::Adjective,
    "short" => OpenClassKind::Adjective,
    "silent" => OpenClassKind::Adjective,
    "silly" => OpenClassKind::Adjective,
    "similar" => OpenClassKind::Adjective,
    "simple" => OpenClassKind::Adjective,
    "small" => OpenClassKind::Adjective,
    "smart" => OpenClassKind::Adjective,
    "smooth" => OpenClassKind::Adjective,
    "soft" => OpenClassKind::Adjective,
    "sour" => OpenClassKind::Adjective,
    "special" => OpenClassKind::Adjective,
    "spicy" => OpenClassKind::Adjective,
    "stale" => OpenClassKind::Adjective,
    "static" => OpenClassKind::Adjective,
    "strange" => OpenClassKind::Adjective,
    "strong" => OpenClassKind::Adjective,
    "structural" => OpenClassKind::Adjective,
    "sure" => OpenClassKind::Adjective,
    "sweet" => OpenClassKind::Adjective,
    "tall" => OpenClassKind::Adjective,
    "thick" => OpenClassKind::Adjective,
    "thin" => OpenClassKind::Adjective,
    "tiny" => OpenClassKind::Adjective,
    "true" => OpenClassKind::Adjective,
    "ugly" => OpenClassKind::Adjective,
    "unusual" => OpenClassKind::Adjective,
    "usual" => OpenClassKind::Adjective,
    "warm" => OpenClassKind::Adjective,
    "weak" => OpenClassKind::Adjective,
    "weekly" => OpenClassKind::Adjective,
    "wet" => OpenClassKind::Adjective,
    "white" => OpenClassKind::Adjective,
    "whole" => OpenClassKind::Adjective,
    "wide" => OpenClassKind::Adjective,
    "wise" => OpenClassKind::Adjective,
    "yearly" => OpenClassKind::Adjective,
    "yellow" => OpenClassKind::Adjective,
    "young" => OpenClassKind::Adjective,

    // Adverbs
    "actually" => OpenClassKind::Adverb,
    "again" => OpenClassKind::Adverb,
    "almost" => OpenClassKind::Adverb,
    "already" => OpenClassKind::Adverb,
    "also" => OpenClassKind::Adverb,
    "always" => OpenClassKind::Adverb,
    "anywhere" => OpenClassKind::Adverb,
    "apart" => OpenClassKind::Adverb,
    "away" => OpenClassKind::Adverb,
    "backward" => OpenClassKind::Adverb,
    "brightly" => OpenClassKind::Adverb,
    "carefully" => OpenClassKind::Adverb,
    "certainly" => OpenClassKind::Adverb,
    "cleanly" => OpenClassKind::Adverb,
    "clearly" => OpenClassKind::Adverb,
    "definitely" => OpenClassKind::Adverb,
    "easily" => OpenClassKind::Adverb,
    "even" => OpenClassKind::Adverb,
    "eventually" => OpenClassKind::Adverb,
    "everywhere" => OpenClassKind::Adverb,
    "finally" => OpenClassKind::Adverb,
    "forward" => OpenClassKind::Adverb,
    "globally" => OpenClassKind::Adverb,
    "happily" => OpenClassKind::Adverb,
    "here" => OpenClassKind::Adverb,
    "immediately" => OpenClassKind::Adverb,
    "lately" => OpenClassKind::Adverb,
    "locally" => OpenClassKind::Adverb,
    "loudly" => OpenClassKind::Adverb,
    "maybe" => OpenClassKind::Adverb,
    "nearly" => OpenClassKind::Adverb,
    "now" => OpenClassKind::Adverb,
    "nowhere" => OpenClassKind::Adverb,
    "often" => OpenClassKind::Adverb,
    "perhaps" => OpenClassKind::Adverb,
    "probably" => OpenClassKind::Adverb,
    "purely" => OpenClassKind::Adverb,
    "quickly" => OpenClassKind::Adverb,
    "quietly" => OpenClassKind::Adverb,
    "quite" => OpenClassKind::Adverb,
    "rarely" => OpenClassKind::Adverb,
    "rather" => OpenClassKind::Adverb,
    "really" => OpenClassKind::Adverb,
    "recently" => OpenClassKind::Adverb,
    "sadly" => OpenClassKind::Adverb,
    "safely" => OpenClassKind::Adverb,
    "seldom" => OpenClassKind::Adverb,
    "silently" => OpenClassKind::Adverb,
    "simply" => OpenClassKind::Adverb,
    "slowly" => OpenClassKind::Adverb,
    "sometimes" => OpenClassKind::Adverb,
    "somewhere" => OpenClassKind::Adverb,
    "soon" => OpenClassKind::Adverb,
    "still" => OpenClassKind::Adverb,
    "suddenly" => OpenClassKind::Adverb,
    "then" => OpenClassKind::Adverb,
    "there" => OpenClassKind::Adverb,
    "today" => OpenClassKind::Adverb,
    "together" => OpenClassKind::Adverb,
    "tomorrow" => OpenClassKind::Adverb,
    "too" => OpenClassKind::Adverb,
    "truly" => OpenClassKind::Adverb,
    "usually" => OpenClassKind::Adverb,
    "very" => OpenClassKind::Adverb,
    "yesterday" => OpenClassKind::Adverb,
};

/// One candidate resolution for an ambiguous lexeme: the class it resolves to
/// when `evidence` holds, and the local-context check that decides whether it
/// does. `evidence` is a human-readable name for *why* — it exists so a
/// reader (or the corpus test) can cite the rationale without re-deriving it
/// from `matches`.
struct Sense {
    kind: OpenClassKind,
    // Only read by the corpus test today (cited in its failure message), so
    // the plain (non-test) build sees it as unread; kept on the struct
    // rather than a parallel test-only table so it can never drift from the
    // rule it documents.
    #[cfg_attr(not(test), allow(dead_code))]
    evidence: &'static str,
    matches: fn(Option<ContextWord<'_>>, Option<ContextWord<'_>>) -> bool,
}

fn previous_is_verb_trigger(
    previous: Option<ContextWord<'_>>,
    _next: Option<ContextWord<'_>>,
) -> bool {
    previous.is_some_and(is_verb_trigger)
}

fn previous_is_nominal_trigger(
    previous: Option<ContextWord<'_>>,
    _next: Option<ContextWord<'_>>,
) -> bool {
    previous.is_some_and(is_nominal_trigger)
}

fn previous_is_nominal_trigger_and_next_is_nounish(
    previous: Option<ContextWord<'_>>,
    next: Option<ContextWord<'_>>,
) -> bool {
    previous.is_some_and(is_nominal_trigger) && next.is_some_and(is_nounish_context)
}

fn previous_is_verb_context(
    previous: Option<ContextWord<'_>>,
    _next: Option<ContextWord<'_>>,
) -> bool {
    previous.is_some_and(is_verb_context)
}

fn next_is_nounish_context(
    _previous: Option<ContextWord<'_>>,
    next: Option<ContextWord<'_>>,
) -> bool {
    next.is_some_and(is_nounish_context)
}

/// `book` and `record` share the same two-sense shape: a preceding verb
/// trigger reads them as a verb (e.g. "I will book a room"), a preceding
/// nominal trigger reads them as a noun (e.g. "the book is old").
const VERB_OR_NOUN_BY_PRECEDING_TRIGGER: &[Sense] = &[
    Sense {
        kind: OpenClassKind::Verb,
        evidence: "preceded by a to-infinitive marker, pronoun/auxiliary subject, or a plural noun subject (a verb trigger)",
        matches: previous_is_verb_trigger,
    },
    Sense {
        kind: OpenClassKind::Noun,
        evidence: "preceded by an article, determiner, preposition, or adjective (a nominal trigger)",
        matches: previous_is_nominal_trigger,
    },
];

fn next_is_auxiliary(_previous: Option<ContextWord<'_>>, next: Option<ContextWord<'_>>) -> bool {
    next.is_some_and(|w| matches!(w.class, PosClass::Function(FunctionKind::Auxiliary)))
}

fn sentence_initial_or_noun_before_verb(
    previous: Option<ContextWord<'_>>,
    next: Option<ContextWord<'_>>,
) -> bool {
    previous.is_none()
        && next.is_some_and(|w| {
            matches!(w.class, PosClass::Open(OpenClassKind::Verb))
                || AMBIGUOUS_WORDS.contains_key(normalize_ascii(w.text).as_str())
        })
}

const AMBIGUOUS_ADJECTIVE_OR_NOUN_OR_VERB: &[Sense] = &[
    Sense {
        kind: OpenClassKind::Verb,
        evidence: "preceded by a to-infinitive marker, pronoun/auxiliary subject, or a plural noun subject (a verb trigger)",
        matches: previous_is_verb_trigger,
    },
    Sense {
        kind: OpenClassKind::Adjective,
        evidence: "preceded by a nominal trigger and followed by a noun-like word, e.g. \"the lead pipe\"",
        matches: previous_is_nominal_trigger_and_next_is_nounish,
    },
    Sense {
        kind: OpenClassKind::Noun,
        evidence: "preceded by a nominal trigger with no following noun-like word",
        matches: previous_is_nominal_trigger,
    },
    Sense {
        kind: OpenClassKind::Noun,
        evidence: "sentence-initial subject followed by a verb",
        matches: sentence_initial_or_noun_before_verb,
    },
];

const VERB_OR_NOUN_WITH_SUBJECT_FALLBACK: &[Sense] = &[
    Sense {
        kind: OpenClassKind::Verb,
        evidence: "preceded by a to-infinitive marker, pronoun/auxiliary subject, or a plural noun subject (a verb trigger)",
        matches: previous_is_verb_trigger,
    },
    Sense {
        kind: OpenClassKind::Noun,
        evidence: "preceded by an article, determiner, preposition, or adjective (a nominal trigger)",
        matches: previous_is_nominal_trigger,
    },
    Sense {
        kind: OpenClassKind::Noun,
        evidence: "sentence-initial subject followed by a verb",
        matches: sentence_initial_or_noun_before_verb,
    },
];

/// Ambiguous words with local-context rules for the contextual annotator.
///
/// Each word's senses are checked in the exact order listed. The first sense
/// whose `matches` fires wins, so **declaration order is precedence**.
static AMBIGUOUS_WORDS: phf::Map<&'static str, &'static [Sense]> = phf_map! {
    "book" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "record" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "lead" => AMBIGUOUS_ADJECTIVE_OR_NOUN_OR_VERB,
    "fast" => &[
        Sense {
            kind: OpenClassKind::Adverb,
            evidence: "preceded by a verb, e.g. \"runs fast\"",
            matches: previous_is_verb_context,
        },
        Sense {
            kind: OpenClassKind::Adjective,
            evidence: "followed by a noun-like word, e.g. \"fast car\"",
            matches: next_is_nounish_context,
        },
    ],
    "answer" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "answers" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "bear" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "bears" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "build" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "call" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "cause" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "causes" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "check" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "code" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "color" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "colors" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "colour" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "colours" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "end" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "face" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "file" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "mark" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "flies" => &[
        Sense {
            kind: OpenClassKind::Noun,
            evidence: "followed by an auxiliary verb (compound noun head, e.g. \"The fruit flies are small\")",
            matches: next_is_auxiliary,
        },
        Sense {
            kind: OpenClassKind::Verb,
            evidence: "preceded by a to-infinitive marker, pronoun/auxiliary subject, or a plural noun subject (a verb trigger)",
            matches: previous_is_verb_trigger,
        },
        Sense {
            kind: OpenClassKind::Noun,
            evidence: "preceded by an article, determiner, preposition, or adjective (a nominal trigger)",
            matches: previous_is_nominal_trigger,
        },
    ],
    "form" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "hand" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "help" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "key" => AMBIGUOUS_ADJECTIVE_OR_NOUN_OR_VERB,
    "light" => AMBIGUOUS_ADJECTIVE_OR_NOUN_OR_VERB,
    "line" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "lock" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "match" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "pack" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "park" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "part" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "place" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "plant" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "play" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "point" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "rock" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "run" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "ship" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "start" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "state" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "step" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "stop" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "switch" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "test" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "time" => VERB_OR_NOUN_WITH_SUBJECT_FALLBACK,
    "type" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "walk" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "watch" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "water" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
    "work" => VERB_OR_NOUN_BY_PRECEDING_TRIGGER,
};

/// A [`Lexicon`] backed by a finite compile-time set of closed-class words.
#[derive(Debug, Default, Clone, Copy)]
pub struct ClosedClassLexicon;

impl ClosedClassLexicon {
    /// Create a new lexicon.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The number of words in the closed-class set.
    #[must_use]
    pub fn word_count() -> usize {
        FUNCTION_WORDS.len()
    }
}

impl Lexicon for ClosedClassLexicon {
    fn classify(&self, word: &str) -> PosClass {
        if let Some(kind) = lookup(word) {
            return PosClass::Function(kind);
        }
        if is_number(word) {
            return PosClass::Number;
        }
        PosClass::Content
    }
}

/// A seed lexicon for Goalpost 2 open-class POS experiments.
///
/// It preserves [`ClosedClassLexicon`] precedence: function words and numbers are
/// classified before the seed noun/verb/adjective/adverb table is considered.
#[derive(Debug, Default, Clone, Copy)]
pub struct SeedOpenClassLexicon;

impl SeedOpenClassLexicon {
    /// Create a new seed lexicon.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The number of words in the open-class seed table.
    #[must_use]
    pub fn word_count() -> usize {
        OPEN_CLASS_WORDS.len()
    }
}

impl Lexicon for SeedOpenClassLexicon {
    fn classify(&self, word: &str) -> PosClass {
        let closed = ClosedClassLexicon::new().classify(word);
        if closed != PosClass::Content {
            return closed;
        }
        lookup_open_class(word).map_or(PosClass::Content, PosClass::Open)
    }
}

/// A deterministic contextual annotator for the Goalpost 2 open-class path.
///
/// It first delegates to [`LexicalAnnotator`] with the supplied [`Lexicon`], so
/// closed-class, number, seed-open-class, punctuation, and proper-noun behavior
/// remain centralized. It then refines only undifferentiated [`PosClass::Content`]
/// tokens whose lexeme has a reviewed contextual rule in the built-in rule set.
#[derive(Debug, Clone, Copy)]
pub struct ContextualOpenClassAnnotator<L = SeedOpenClassLexicon> {
    lexicon: L,
}

impl<L> ContextualOpenClassAnnotator<L> {
    /// Create a contextual annotator over `lexicon`.
    #[must_use]
    pub fn new(lexicon: L) -> Self {
        Self { lexicon }
    }
}

impl Default for ContextualOpenClassAnnotator<SeedOpenClassLexicon> {
    fn default() -> Self {
        Self::new(SeedOpenClassLexicon::new())
    }
}

impl<L> Annotator for ContextualOpenClassAnnotator<L>
where
    L: Lexicon + Clone,
{
    fn pass_identity(&self) -> PassIdentity {
        PassIdentity {
            pass_id: "classify",
            rule_id: "contextual-open-class-annotator",
        }
    }

    fn annotate(&self, source: &str, tree: &Tree) -> Vec<Token> {
        let mut tokens = LexicalAnnotator::new(self.lexicon.clone()).annotate(source, tree);

        for i in 0..tokens.len() {
            if tokens[i].class != PosClass::Content {
                continue;
            }

            let word = tokens[i].span.slice(source);
            let prev = context_word(source, &tokens, i.checked_sub(1));
            let next = context_word(source, &tokens, i.checked_add(1));
            let kind = contextual_kind(word, prev, next)
                .or_else(|| imperative_exclamation_verb(word, prev, next, &tokens, i, source))
                .or_else(|| morphological_kind(word, prev));
            let Some(kind) = kind else {
                continue;
            };
            tokens[i].class = PosClass::Open(kind);
        }

        tokens
    }

    fn annotate_syntactic_roles(&self, source: &str, tree: &Tree) -> Vec<SyntacticSpan> {
        let mut leaves = Vec::new();
        collect_tree_leaves(&tree.root, &mut leaves);

        let mut spans = Vec::new();
        let mut used_as_closer = vec![false; leaves.len()];
        let mut i = 0;
        while i < leaves.len() {
            if !leaves[i].is_word && !used_as_closer[i] {
                let open_text = leaves[i].span.slice(source);
                if let Some(expected_close) = matching_quote_closer(open_text) {
                    if let Some(close_idx) =
                        find_matching_closer(&leaves, i, expected_close, source)
                    {
                        used_as_closer[close_idx] = true;
                        if let Some(roles) = classify_quoted_span(&leaves, i, close_idx, source) {
                            spans.push(SyntacticSpan {
                                span: Span::new(leaves[i].span.start, leaves[close_idx].span.end),
                                roles,
                            });
                        }
                    }
                }
            }
            i += 1;
        }
        spans
    }
}

#[derive(Debug, Clone, Copy)]
struct LeafToken {
    span: Span,
    is_word: bool,
}

fn collect_tree_leaves(node: &Node, out: &mut Vec<LeafToken>) {
    match node {
        Node::Document(children) => {
            for child in children {
                collect_tree_leaves(child, out);
            }
        }
        Node::Sentence { parts, .. } => {
            for part in parts {
                collect_tree_leaves(part, out);
            }
        }
        Node::Word { span } => out.push(LeafToken {
            span: *span,
            is_word: true,
        }),
        Node::Punct { span } => out.push(LeafToken {
            span: *span,
            is_word: false,
        }),
    }
}

fn matching_quote_closer(open: &str) -> Option<&'static str> {
    match open {
        "“" => Some("”"),
        "\"" => Some("\""),
        "‘" => Some("’"),
        "'" => Some("'"),
        _ => None,
    }
}

fn find_matching_closer(
    leaves: &[LeafToken],
    open_idx: usize,
    expected_close: &str,
    source: &str,
) -> Option<usize> {
    let open_text = leaves[open_idx].span.slice(source);
    let mut depth = 1usize;
    for (idx, leaf) in leaves.iter().enumerate().skip(open_idx + 1) {
        if leaf.is_word {
            continue;
        }
        let text = leaf.span.slice(source);
        if text == expected_close {
            depth -= 1;
            if depth == 0 {
                return Some(idx);
            }
        } else if open_text != expected_close && text == open_text {
            depth += 1;
        }
    }
    None
}

fn is_linking_or_metalinguistic_verb(word: &str) -> bool {
    matches!(
        word.to_ascii_lowercase().as_str(),
        "is" | "was"
            | "are"
            | "were"
            | "be"
            | "being"
            | "been"
            | "becomes"
            | "became"
            | "seems"
            | "seemed"
            | "appears"
            | "appeared"
            | "means"
            | "meant"
            | "contains"
            | "contained"
            | "has"
            | "have"
            | "had"
            | "denotes"
            | "represents"
            | "functions"
            | "acts"
            | "serves"
            | "remains"
            | "remained"
            | "feels"
            | "sounds"
            | "looks"
            | "reads"
    )
}

fn is_modal_before_be(leaves: &[LeafToken], after_idx: usize, source: &str) -> bool {
    let Some(modal) = leaves.get(after_idx).filter(|leaf| leaf.is_word) else {
        return false;
    };
    let Some(next) = leaves.get(after_idx + 1).filter(|leaf| leaf.is_word) else {
        return false;
    };
    matches!(
        modal.span.slice(source).to_ascii_lowercase().as_str(),
        "can" | "could" | "may" | "might" | "must" | "shall" | "should" | "will" | "would"
    ) && next.span.slice(source).eq_ignore_ascii_case("be")
}

fn is_reporting_verb(word: &str) -> bool {
    matches!(
        word.to_ascii_lowercase().as_str(),
        "said"
            | "says"
            | "say"
            | "shouted"
            | "shouts"
            | "shout"
            | "cried"
            | "cries"
            | "cry"
            | "asked"
            | "asks"
            | "ask"
            | "inquired"
            | "inquires"
            | "replied"
            | "replies"
            | "answered"
            | "answers"
            | "whispered"
            | "whispers"
            | "muttered"
            | "mutters"
            | "yelled"
            | "yells"
            | "called"
            | "calls"
            | "exclaimed"
            | "exclaims"
            | "added"
            | "adds"
            | "noted"
            | "notes"
            | "wrote"
            | "writes"
            | "observed"
            | "observes"
            | "murmured"
            | "murmurs"
            | "declared"
            | "declares"
            | "remarked"
            | "remarks"
            | "responded"
            | "responds"
    )
}

fn is_sentence_boundary_punct(text: &str) -> bool {
    matches!(text, "." | "!" | "?" | ";" | ":")
}

fn imperative_exclamation_verb(
    word: &str,
    prev: Option<ContextWord<'_>>,
    next: Option<ContextWord<'_>>,
    tokens: &[Token],
    index: usize,
    source: &str,
) -> Option<OpenClassKind> {
    if prev.is_some() || next.is_some() {
        return None;
    }
    let followed_by_bang = tokens
        .get(index + 1)
        .is_some_and(|tok| tok.class == PosClass::Punctuation && tok.span.slice(source) == "!");
    if !followed_by_bang {
        return None;
    }
    let lower = normalize_ascii(word);
    let senses = AMBIGUOUS_WORDS.get(lower.as_str())?;
    senses
        .iter()
        .any(|sense| sense.kind == OpenClassKind::Verb)
        .then_some(OpenClassKind::Verb)
}

fn followed_by_linking_verb(leaves: &[LeafToken], close_idx: usize, source: &str) -> bool {
    let Some(after) = leaves.get(close_idx + 1) else {
        return false;
    };
    if !after.is_word {
        return false;
    }
    let after_text = after.span.slice(source);
    if is_linking_or_metalinguistic_verb(after_text)
        || is_modal_before_be(leaves, close_idx + 1, source)
    {
        return true;
    }
    if matches!(after_text.to_ascii_lowercase().as_str(), "and" | "or") {
        if let Some(next_open) = leaves.get(close_idx + 2).filter(|leaf| !leaf.is_word) {
            if let Some(expected_close) = matching_quote_closer(next_open.span.slice(source)) {
                if let Some(next_close) =
                    find_matching_closer(leaves, close_idx + 2, expected_close, source)
                {
                    return followed_by_linking_verb(leaves, next_close, source);
                }
            }
        }
    }
    false
}

fn classify_quoted_span(
    leaves: &[LeafToken],
    open_idx: usize,
    close_idx: usize,
    source: &str,
) -> Option<Vec<SyntacticRole>> {
    let inner = &leaves[open_idx + 1..close_idx];
    if !inner.iter().any(|leaf| leaf.is_word) {
        return None;
    }

    if let Some(after) = leaves.get(close_idx + 1) {
        if after.is_word && is_reporting_verb(after.span.slice(source)) {
            return Some(vec![SyntacticRole::Utterance]);
        }
    }

    if followed_by_linking_verb(leaves, close_idx, source) {
        let starts_clause = match open_idx.checked_sub(1).and_then(|idx| leaves.get(idx)) {
            None => true,
            Some(prev) if !prev.is_word => {
                let prev_text = prev.span.slice(source);
                is_sentence_boundary_punct(prev_text)
                    || matches!(prev_text, "“" | "\"" | "‘" | "'")
                    || prev_text == ","
            }
            Some(prev) => matches!(
                prev.span.slice(source).to_ascii_lowercase().as_str(),
                "and" | "or" | "that" | "word" | "verb" | "noun"
            ),
        };
        if starts_clause {
            return Some(vec![SyntacticRole::Subject, SyntacticRole::Mention]);
        }
        return Some(vec![SyntacticRole::Mention]);
    }

    if let Some(prev) = open_idx.checked_sub(1).and_then(|idx| leaves.get(idx)) {
        if !prev.is_word && prev.span.slice(source) == "," {
            if let Some(before_comma) = open_idx.checked_sub(2).and_then(|idx| leaves.get(idx)) {
                if before_comma.is_word && is_reporting_verb(before_comma.span.slice(source)) {
                    return Some(vec![SyntacticRole::Utterance]);
                }
            }
        }
    }

    if let Some(last_inner) = inner.last().filter(|leaf| !leaf.is_word) {
        if matches!(last_inner.span.slice(source), "!" | "?") {
            return Some(vec![SyntacticRole::Utterance]);
        }
    }

    if let Some(prev) = open_idx.checked_sub(1).and_then(|idx| leaves.get(idx)) {
        if prev.is_word && !is_reporting_verb(prev.span.slice(source)) {
            return Some(vec![SyntacticRole::Mention]);
        }
    }

    None
}

#[derive(Debug, Clone, Copy)]
struct ContextWord<'a> {
    text: &'a str,
    class: PosClass,
}

fn context_word<'a>(
    source: &'a str,
    tokens: &[Token],
    index: Option<usize>,
) -> Option<ContextWord<'a>> {
    let index = index?;
    let token = tokens.get(index)?;
    if matches!(token.class, PosClass::Punctuation | PosClass::Quote) {
        return None;
    }
    Some(ContextWord {
        text: token.span.slice(source),
        class: token.class,
    })
}

/// Resolve an ambiguous open-class word from its local context, or `None` if
/// `word` isn't in [`AMBIGUOUS_WORDS`] or none of its senses' evidence holds.
///
/// This is purely data-driven: [`AMBIGUOUS_WORDS`] names every rule, in
/// precedence order, and this function is nothing more than "find the first
/// one whose evidence matches."
fn contextual_kind(
    word: &str,
    previous: Option<ContextWord<'_>>,
    next: Option<ContextWord<'_>>,
) -> Option<OpenClassKind> {
    let normalized = normalize_ascii(word);
    let senses = AMBIGUOUS_WORDS.get(normalized.as_str())?;
    senses
        .iter()
        .find(|sense| (sense.matches)(previous, next))
        .map(|sense| sense.kind)
}

/// Non-participial `-ed` adjectives that must not be tagged as verbs by
/// morphology or conjugation fallback.
const ED_ADJECTIVE_EXCEPTIONS: &[&str] = &[
    "aged", "beloved", "blessed", "crooked", "learned", "naked", "rugged", "sacred", "wicked",
];

/// Deterministic derivational and context-gated inflectional morphology fallback
/// for unlisted open-class English words.
fn morphological_kind(word: &str, previous: Option<ContextWord<'_>>) -> Option<OpenClassKind> {
    if word.len() < 5 || !word.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let lower = normalize_ascii(word);

    if ED_ADJECTIVE_EXCEPTIONS.contains(&lower.as_str()) {
        return Some(OpenClassKind::Adjective);
    }

    // Context-gated inflectional verbs (-ing / -ed after auxiliary, pronoun, or "to").
    let has_verb_aux = previous.is_some_and(|w| {
        w.text.eq_ignore_ascii_case("to")
            || matches!(
                w.class,
                PosClass::Function(FunctionKind::Auxiliary)
                    | PosClass::Function(FunctionKind::Pronoun)
            )
    });
    if has_verb_aux
        && ((lower.len() >= 6 && lower.ends_with("ing"))
            || (lower.len() >= 5 && lower.ends_with("ed")))
    {
        return Some(OpenClassKind::Verb);
    }

    // Known -ly non-adverbs: separate adjectives, nouns, and verb/ambiguous stems.
    const LY_ADJECTIVE_EXCEPTIONS: &[&str] = &[
        "costly", "curly", "daily", "deadly", "early", "elderly", "friendly", "ghostly", "jolly",
        "likely", "lively", "lonely", "lovely", "monthly", "orderly", "silly", "timely", "ugly",
        "unlikely", "weekly", "yearly",
    ];
    const LY_NOUN_EXCEPTIONS: &[&str] = &["belly", "family", "jelly"];
    const LY_VERB_EXCEPTIONS: &[&str] = &["apply", "comply", "imply", "multiply"];
    const LY_UNCLASSIFIED_EXCEPTIONS: &[&str] = &["bully", "rally", "reply", "supply"];
    if lower.ends_with("ly") {
        if LY_ADJECTIVE_EXCEPTIONS.contains(&lower.as_str()) {
            return Some(OpenClassKind::Adjective);
        }
        if LY_NOUN_EXCEPTIONS.contains(&lower.as_str()) {
            return Some(OpenClassKind::Noun);
        }
        if LY_VERB_EXCEPTIONS.contains(&lower.as_str()) {
            return Some(OpenClassKind::Verb);
        }
        if LY_UNCLASSIFIED_EXCEPTIONS.contains(&lower.as_str()) {
            return None;
        }
        return Some(OpenClassKind::Adverb);
    }

    // Derivational noun suffixes.
    if [
        "tion", "tions", "sion", "sions", "ment", "ments", "ness", "nesses", "ity", "ities",
        "ance", "ances", "ence", "ences", "ship", "ships", "hood", "hoods",
    ]
    .iter()
    .any(|suffix| lower.len() > suffix.len() + 2 && lower.ends_with(suffix))
    {
        return Some(OpenClassKind::Noun);
    }

    // Derivational adjective suffixes.
    if ["able", "ible", "ous", "ful", "less", "ive", "ical", "ic"]
        .iter()
        .any(|suffix| lower.len() > suffix.len() + 2 && lower.ends_with(suffix))
    {
        return Some(OpenClassKind::Adjective);
    }

    None
}

fn is_nominal_trigger(word: ContextWord<'_>) -> bool {
    matches!(
        word.class,
        PosClass::Function(FunctionKind::Article)
            | PosClass::Function(FunctionKind::Determiner)
            | PosClass::Function(FunctionKind::Preposition)
            | PosClass::Open(OpenClassKind::Adjective)
    ) && !word.text.eq_ignore_ascii_case("to")
}

fn is_verb_trigger(word: ContextWord<'_>) -> bool {
    word.text.eq_ignore_ascii_case("to")
        || matches!(
            word.class,
            PosClass::Function(FunctionKind::Pronoun)
                | PosClass::Function(FunctionKind::Auxiliary)
                | PosClass::Open(OpenClassKind::Noun)
                | PosClass::ProperNoun
        )
        || (matches!(word.class, PosClass::Content) && looks_plural_subject(word.text))
}

fn is_verb_context(word: ContextWord<'_>) -> bool {
    matches!(word.class, PosClass::Open(OpenClassKind::Verb))
}

fn is_nounish_context(word: ContextWord<'_>) -> bool {
    matches!(
        word.class,
        PosClass::Content
            | PosClass::Open(OpenClassKind::Noun | OpenClassKind::Adjective)
            | PosClass::ProperNoun
    )
}

fn looks_plural_subject(word: &str) -> bool {
    let normalized = normalize_ascii(word);
    normalized.len() > 1 && normalized.ends_with('s') && !normalized.ends_with("ss")
}

fn normalize_ascii(word: &str) -> String {
    word.to_ascii_lowercase()
}

/// Look a word up in the closed-class set, case-insensitively and tolerant of a
/// typographic apostrophe (U+2019) in contractions.
fn lookup(word: &str) -> Option<FunctionKind> {
    if let Some(kind) = FUNCTION_WORDS.get(word) {
        return Some(*kind);
    }
    // Normalize only when needed: lowercase any ASCII uppercase, and fold a
    // curly apostrophe to a straight one so `don\u{2019}t` matches `don't`.
    if word.bytes().any(|b| b.is_ascii_uppercase()) || word.contains('\u{2019}') {
        let normalized: String = word
            .chars()
            .map(|c| if c == '\u{2019}' { '\'' } else { c })
            .collect::<String>()
            .to_ascii_lowercase();
        return FUNCTION_WORDS.get(normalized.as_str()).copied();
    }
    None
}

fn is_base_verb_stem(stem: &str, allow_ambiguous: bool) -> bool {
    let is_entry = OPEN_CLASS_WORDS.get(stem) == Some(&OpenClassKind::Verb)
        || (allow_ambiguous
            && AMBIGUOUS_WORDS
                .get(stem)
                .is_some_and(|senses| senses.iter().any(|s| s.kind == OpenClassKind::Verb)));
    if !is_entry {
        return false;
    }
    // Reject already-inflected entries in OPEN_CLASS_WORDS (`earning`, `belonging`,
    // `walked`) so conjugation cannot stack (`earnings`, `belongings`).
    if let Some(root) = stem.strip_suffix("ing") {
        if root.len() >= 2 && stem_with_suffix_candidates(root, true) {
            return false;
        }
    }
    if let Some(root) = stem.strip_suffix("ed") {
        if root.len() >= 2 && stem_with_suffix_candidates(root, true) {
            return false;
        }
    }
    true
}

fn stem_with_suffix_candidates(stem: &str, allow_ambiguous: bool) -> bool {
    if is_base_verb_stem(stem, allow_ambiguous) {
        return true;
    }
    // Silent-e restoration (`twinkled` -> `twinkle`, `admiring` -> `admire`).
    // Skip stems already ending in `e` (`seed` -> `se + e` = `see`) so `-eed`
    // words never match `-ee` verbs via single-`d` restoration.
    if !stem.ends_with('e') {
        let mut with_e = String::with_capacity(stem.len() + 1);
        with_e.push_str(stem);
        with_e.push('e');
        if is_base_verb_stem(&with_e, allow_ambiguous) {
            return true;
        }
    }
    // Doubled-consonant deduplication (`submitted` -> `submit`, `stopped` -> `stop`, `signalled` -> `signal`).
    let bytes = stem.as_bytes();
    if bytes.len() >= 3 && bytes[bytes.len() - 1] == bytes[bytes.len() - 2] {
        let deduped = &stem[..stem.len() - 1];
        if is_base_verb_stem(deduped, allow_ambiguous) {
            return true;
        }
    }
    false
}

/// Resolve regular English verb conjugations (`-s`, `-es`, `-ies`, `-ed`,
/// `-d`, `-ied`, `-ing`) from any known verb stem in `OPEN_CLASS_WORDS` (or
/// `AMBIGUOUS_WORDS` for unambiguous `-ed`/`-ing` forms).
fn lookup_verb_conjugation(lower: &str) -> Option<OpenClassKind> {
    if lower.len() < 4 || !lower.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    if let Some(stem) = lower.strip_suffix("ies") {
        if !stem.is_empty() {
            let mut with_y = String::with_capacity(stem.len() + 1);
            with_y.push_str(stem);
            with_y.push('y');
            if is_base_verb_stem(&with_y, false) {
                return Some(OpenClassKind::Verb);
            }
        }
    }
    if let Some(stem) = lower.strip_suffix("es") {
        if stem.len() >= 2 && is_base_verb_stem(stem, false) {
            return Some(OpenClassKind::Verb);
        }
    }
    if let Some(stem) = lower.strip_suffix('s') {
        if stem.len() >= 2 && is_base_verb_stem(stem, false) {
            return Some(OpenClassKind::Verb);
        }
    }
    if let Some(stem) = lower.strip_suffix("ied") {
        if !stem.is_empty() {
            let mut with_y = String::with_capacity(stem.len() + 1);
            with_y.push_str(stem);
            with_y.push('y');
            if is_base_verb_stem(&with_y, true) {
                return Some(OpenClassKind::Verb);
            }
        }
    }
    if let Some(stem) = lower.strip_suffix("ed") {
        if stem.len() >= 2 && stem_with_suffix_candidates(stem, true) {
            return Some(OpenClassKind::Verb);
        }
    }
    if let Some(stem) = lower.strip_suffix("ying") {
        if !stem.is_empty() {
            let mut with_ie = String::with_capacity(stem.len() + 2);
            with_ie.push_str(stem);
            with_ie.push_str("ie");
            if is_base_verb_stem(&with_ie, true) {
                return Some(OpenClassKind::Verb);
            }
        }
    }
    if let Some(stem) = lower.strip_suffix("ing") {
        if stem.len() >= 2 && stem_with_suffix_candidates(stem, true) {
            return Some(OpenClassKind::Verb);
        }
    }
    None
}

/// Look a word up in the open-class seed set, case-insensitively, falling back
/// to regular verb conjugations of known verb stems.
fn lookup_open_class(word: &str) -> Option<OpenClassKind> {
    if let Some(kind) = OPEN_CLASS_WORDS.get(word) {
        return Some(*kind);
    }
    let normalized = if word.bytes().any(|b| b.is_ascii_uppercase()) {
        Some(word.to_ascii_lowercase())
    } else {
        None
    };
    let lower = normalized.as_deref().unwrap_or(word);
    if normalized.is_some() {
        if let Some(kind) = OPEN_CLASS_WORDS.get(lower) {
            return Some(*kind);
        }
    }
    if !AMBIGUOUS_WORDS.contains_key(lower) && !ED_ADJECTIVE_EXCEPTIONS.contains(&lower) {
        return lookup_verb_conjugation(lower);
    }
    None
}

/// Whether `word` exactly matches the shared numeric-token grammar.
fn is_number(word: &str) -> bool {
    numeric_prefix_len(word) == Some(word.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use colorful_core::{Annotator, Node, Span};

    fn classify(word: &str) -> PosClass {
        ClosedClassLexicon::new().classify(word)
    }

    fn seed_classify(word: &str) -> PosClass {
        SeedOpenClassLexicon::new().classify(word)
    }

    fn word(start: usize, end: usize) -> Node {
        Node::Word {
            span: Span::new(start, end),
        }
    }

    fn punct(start: usize, end: usize) -> Node {
        Node::Punct {
            span: Span::new(start, end),
        }
    }

    fn document(source: &str, spans: &[(usize, usize)]) -> colorful_core::Tree {
        colorful_core::Tree::document(vec![Node::Sentence {
            span: Span::new(0, source.len()),
            parts: spans
                .iter()
                .map(|&(start, end)| {
                    let slice = &source[start..end];
                    if slice.chars().all(|c| c.is_alphanumeric()) {
                        word(start, end)
                    } else {
                        punct(start, end)
                    }
                })
                .collect(),
        }])
    }

    fn contextual_classes(source: &str, spans: &[(usize, usize)]) -> Vec<PosClass> {
        ContextualOpenClassAnnotator::new(SeedOpenClassLexicon::new())
            .annotate(source, &document(source, spans))
            .into_iter()
            .map(|token| token.class)
            .collect()
    }

    #[test]
    fn contextual_annotator_disambiguates_ambiguous_open_class_words() {
        let source = "the book I book rooms the fast river connects fast";
        let spans = [
            (0, 3),
            (4, 8),
            (9, 10),
            (11, 15),
            (16, 21),
            (22, 25),
            (26, 30),
            (31, 36),
            (37, 45),
            (46, 50),
        ];

        assert_eq!(
            contextual_classes(source, &spans),
            vec![
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Noun),
                PosClass::Function(FunctionKind::Pronoun),
                PosClass::Open(OpenClassKind::Verb),
                PosClass::Content,
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Adjective),
                PosClass::Open(OpenClassKind::Noun),
                PosClass::Open(OpenClassKind::Verb),
                PosClass::Open(OpenClassKind::Adverb),
            ]
        );
    }

    #[test]
    fn contextual_annotator_covers_record_and_lead_roles() {
        let source = "the record I record notes the lead river they lead teams the lead";
        let spans = [
            (0, 3),
            (4, 10),
            (11, 12),
            (13, 19),
            (20, 25),
            (26, 29),
            (30, 34),
            (35, 40),
            (41, 45),
            (46, 50),
            (51, 56),
            (57, 60),
            (61, 65),
        ];

        assert_eq!(
            contextual_classes(source, &spans),
            vec![
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Noun),
                PosClass::Function(FunctionKind::Pronoun),
                PosClass::Open(OpenClassKind::Verb),
                PosClass::Content,
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Adjective),
                PosClass::Open(OpenClassKind::Noun),
                PosClass::Function(FunctionKind::Pronoun),
                PosClass::Open(OpenClassKind::Verb),
                PosClass::Content,
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Noun),
            ]
        );
    }

    #[test]
    fn contextual_annotator_preserves_existing_precedence() {
        let source = "the cat writes 3 unlisted.";
        let spans = [(0, 3), (4, 7), (8, 14), (15, 16), (17, 25), (25, 26)];

        assert_eq!(
            contextual_classes(source, &spans),
            vec![
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Noun),
                PosClass::Open(OpenClassKind::Verb),
                PosClass::Number,
                PosClass::Content,
                PosClass::Punctuation,
            ]
        );
    }

    #[test]
    fn ambiguous_word_corpus_matches_expected_sense_with_rationale() {
        /// One documented example per sense in [`AMBIGUOUS_WORDS`]: the
        /// ambiguous word, the local context that should trigger a sense (as
        /// already-classified neighbors, exercising `contextual_kind`
        /// directly rather than a full sentence), and the expected class.
        /// "Why" isn't restated here — it's read straight from the matched
        /// `Sense::evidence`, so this corpus can never drift from the actual
        /// rationale authored in the rule table.
        struct Case {
            word: &'static str,
            previous: Option<(&'static str, PosClass)>,
            next: Option<(&'static str, PosClass)>,
            expected: Option<OpenClassKind>,
        }

        fn ctx(pair: Option<(&'static str, PosClass)>) -> Option<ContextWord<'static>> {
            pair.map(|(text, class)| ContextWord { text, class })
        }

        const AUX: PosClass = PosClass::Function(FunctionKind::Auxiliary);
        const PRONOUN: PosClass = PosClass::Function(FunctionKind::Pronoun);
        const ARTICLE: PosClass = PosClass::Function(FunctionKind::Article);
        const PREPOSITION: PosClass = PosClass::Function(FunctionKind::Preposition);
        const VERB: PosClass = PosClass::Open(OpenClassKind::Verb);

        const CASES: &[Case] = &[
            Case {
                word: "book",
                previous: Some(("will", AUX)),
                next: None,
                expected: Some(OpenClassKind::Verb),
            },
            Case {
                word: "book",
                previous: Some(("the", ARTICLE)),
                next: None,
                expected: Some(OpenClassKind::Noun),
            },
            Case {
                word: "record",
                previous: Some(("they", PRONOUN)),
                next: None,
                expected: Some(OpenClassKind::Verb),
            },
            Case {
                word: "record",
                previous: Some(("a", ARTICLE)),
                next: None,
                expected: Some(OpenClassKind::Noun),
            },
            Case {
                word: "lead",
                previous: Some(("to", PREPOSITION)),
                next: None,
                expected: Some(OpenClassKind::Verb),
            },
            Case {
                word: "lead",
                previous: Some(("the", ARTICLE)),
                next: Some(("pipe", PosClass::Content)),
                expected: Some(OpenClassKind::Adjective),
            },
            Case {
                word: "lead",
                previous: Some(("the", ARTICLE)),
                next: None,
                expected: Some(OpenClassKind::Noun),
            },
            Case {
                word: "fast",
                previous: Some(("runs", VERB)),
                next: None,
                expected: Some(OpenClassKind::Adverb),
            },
            Case {
                word: "fast",
                previous: None,
                next: Some(("car", PosClass::Content)),
                expected: Some(OpenClassKind::Adjective),
            },
            Case {
                word: "fast",
                previous: None,
                next: None,
                expected: None,
            },
            Case {
                word: "spring",
                previous: Some(("the", ARTICLE)),
                next: None,
                expected: None,
            },
        ];

        for case in CASES {
            let previous = ctx(case.previous);
            let next = ctx(case.next);

            // The oracle: the actual production function, not a re-derived
            // lookup -- a regression in contextual_kind itself (e.g. a wrong
            // fallback) must fail this assertion.
            let got = contextual_kind(case.word, previous, next);

            // Only for the failure message: find which Sense (if any) this
            // case's context matches, so the panic cites the real rule's own
            // evidence rather than a rationale restated in the test.
            let normalized = case.word.to_ascii_lowercase();
            let matched = AMBIGUOUS_WORDS
                .get(normalized.as_str())
                .and_then(|senses| senses.iter().find(|sense| (sense.matches)(previous, next)));

            assert_eq!(
                got,
                case.expected,
                "{}: {}",
                case.word,
                matched.map_or("no sense's evidence matched", |sense| sense.evidence)
            );
        }
    }

    /// One representative word per [`FunctionKind`] variant, via an
    /// exhaustive match with no catch-all arm: adding an eighth
    /// `FunctionKind` variant without adding a case here is a compile
    /// error, not a silently-uncovered kind.
    fn representative_word(kind: FunctionKind) -> &'static str {
        match kind {
            FunctionKind::Article => "the",
            FunctionKind::Preposition => "of",
            FunctionKind::Conjunction => "and",
            FunctionKind::Pronoun => "they",
            FunctionKind::Auxiliary => "is",
            FunctionKind::Determiner => "each",
            FunctionKind::Negator => "not",
        }
    }

    #[test]
    fn classifies_each_function_kind() {
        // Proves LEX-1: a representative word for each of the seven
        // FunctionKind variants classifies to exactly that kind. This is
        // distinct from LEX-7/negation_is_its_own_kind below, which proves
        // two specific negator words (not just "one representative word per
        // kind") classify as Negator.
        let test_kind = |kind: FunctionKind| {
            let word = representative_word(kind);
            assert_eq!(
                classify(word),
                PosClass::Function(kind),
                "expected {word:?} to classify as {kind:?}"
            );
        };

        let mut verified = std::collections::HashSet::new();
        let mut run_and_record = |kind: FunctionKind| {
            verified.insert(kind);
            match kind {
                FunctionKind::Article => test_kind(FunctionKind::Article),
                FunctionKind::Preposition => test_kind(FunctionKind::Preposition),
                FunctionKind::Conjunction => test_kind(FunctionKind::Conjunction),
                FunctionKind::Pronoun => test_kind(FunctionKind::Pronoun),
                FunctionKind::Auxiliary => test_kind(FunctionKind::Auxiliary),
                FunctionKind::Determiner => test_kind(FunctionKind::Determiner),
                FunctionKind::Negator => test_kind(FunctionKind::Negator),
            }
        };

        run_and_record(FunctionKind::Article);
        run_and_record(FunctionKind::Preposition);
        run_and_record(FunctionKind::Conjunction);
        run_and_record(FunctionKind::Pronoun);
        run_and_record(FunctionKind::Auxiliary);
        run_and_record(FunctionKind::Determiner);
        run_and_record(FunctionKind::Negator);

        // Ensure every variant in verified is checked against compile-time variants
        for &kind in &verified {
            match kind {
                FunctionKind::Article => {}
                FunctionKind::Preposition => {}
                FunctionKind::Conjunction => {}
                FunctionKind::Pronoun => {}
                FunctionKind::Auxiliary => {}
                FunctionKind::Determiner => {}
                FunctionKind::Negator => {}
            }
        }

        // Failure here guarantees omission of any newly added FunctionKind variants
        assert_eq!(
            verified.len(),
            7,
            "not all FunctionKind variants were executed by the test"
        );
    }

    #[test]
    fn lookup_is_case_insensitive() {
        assert_eq!(classify("The"), PosClass::Function(FunctionKind::Article));
        assert_eq!(
            classify("AND"),
            PosClass::Function(FunctionKind::Conjunction)
        );
    }

    #[test]
    fn content_words_are_undifferentiated() {
        assert_eq!(classify("cat"), PosClass::Content);
        assert_eq!(classify("running"), PosClass::Content);
        // Proper-noun detection is the caller's job, not the lexicon's.
        assert_eq!(classify("Paris"), PosClass::Content);
    }

    #[test]
    fn seed_open_class_lexicon_tags_representative_content_words() {
        assert_eq!(seed_classify("cat"), PosClass::Open(OpenClassKind::Noun));
        assert_eq!(
            seed_classify("connects"),
            PosClass::Open(OpenClassKind::Verb)
        );
        assert_eq!(
            seed_classify("quick"),
            PosClass::Open(OpenClassKind::Adjective)
        );
        assert_eq!(
            seed_classify("silently"),
            PosClass::Open(OpenClassKind::Adverb)
        );
        assert_eq!(seed_classify("CAT"), PosClass::Open(OpenClassKind::Noun));
        assert!(SeedOpenClassLexicon::word_count() >= 12);
    }

    #[test]
    fn seed_open_class_lexicon_preserves_closed_class_and_number_precedence() {
        assert_eq!(
            seed_classify("the"),
            PosClass::Function(FunctionKind::Article)
        );
        assert_eq!(seed_classify("150"), PosClass::Number);
        assert_eq!(seed_classify("unlisted"), PosClass::Content);
    }

    #[test]
    fn numbers_are_recognized() {
        assert_eq!(classify("150"), PosClass::Number);
        assert_eq!(classify("3.14"), PosClass::Number);
        assert_eq!(classify("1,000"), PosClass::Number);
        // A word with letters is content, even if it contains digits.
        assert_eq!(classify("covid19"), PosClass::Content);
        // Bare punctuation is not a number.
        assert_eq!(classify("."), PosClass::Content);
    }

    #[test]
    fn set_is_nonempty_and_reasonably_sized() {
        // A sanity floor; word_count() is the authoritative current size.
        assert!(ClosedClassLexicon::word_count() >= 150);
    }

    #[test]
    fn contractions_are_classified() {
        // Negative contractions are auxiliaries; pronoun+aux contractions are
        // pronouns. These are exactly the everyday words the product must reveal.
        assert_eq!(
            classify("don't"),
            PosClass::Function(FunctionKind::Auxiliary)
        );
        assert_eq!(
            classify("isn't"),
            PosClass::Function(FunctionKind::Auxiliary)
        );
        assert_eq!(
            classify("can't"),
            PosClass::Function(FunctionKind::Auxiliary)
        );
        assert_eq!(classify("I'm"), PosClass::Function(FunctionKind::Pronoun));
        assert_eq!(
            classify("they're"),
            PosClass::Function(FunctionKind::Pronoun)
        );
        assert_eq!(classify("we've"), PosClass::Function(FunctionKind::Pronoun));
        assert_eq!(classify("it's"), PosClass::Function(FunctionKind::Pronoun));
    }

    #[test]
    fn negation_is_its_own_kind() {
        assert_eq!(classify("not"), PosClass::Function(FunctionKind::Negator));
        assert_eq!(classify("never"), PosClass::Function(FunctionKind::Negator));
    }

    #[test]
    fn curly_apostrophe_contractions_match() {
        // A typographic apostrophe (U+2019) normalizes to a straight one.
        assert_eq!(
            classify("don\u{2019}t"),
            PosClass::Function(FunctionKind::Auxiliary)
        );
        assert_eq!(
            classify("I\u{2019}m"),
            PosClass::Function(FunctionKind::Pronoun)
        );
    }

    #[test]
    fn malformed_numbers_are_not_numbers() {
        // A numeric token must start and end with a digit.
        assert_eq!(classify("3."), PosClass::Content);
        assert_eq!(classify(".5"), PosClass::Content);
        assert_eq!(classify("3.."), PosClass::Content);
    }

    #[test]
    fn unicode_numerals_are_numbers() {
        // The parser's `\p{N}` accepts non-ASCII digits, so the lexicon must too,
        // or the pipeline disagrees with itself.
        assert_eq!(classify("\u{0663}"), PosClass::Number); // Arabic-Indic three
        assert_eq!(classify("\u{FF13}"), PosClass::Number); // full-width three
    }

    #[test]
    fn every_phf_entry_resolves_to_its_own_value() {
        // These three tables are perfect hash maps built at compile time, so
        // their lookup correctness is a property of whichever `phf` generator
        // built them, not of the word data. Every other test here reaches the
        // tables through `classify`, which only ever exercises the handful of
        // keys those tests name; a generator that mislaid an unnamed key would
        // go unnoticed. Walk each table's own entries and require the public
        // `get` path to return that same entry, so the pairing is checked for
        // every key rather than for the sampled ones.
        for (word, kind) in &FUNCTION_WORDS {
            assert_eq!(
                FUNCTION_WORDS.get(word),
                Some(kind),
                "FUNCTION_WORDS entry {word:?} did not resolve to its own value"
            );
        }
        for (word, kind) in &OPEN_CLASS_WORDS {
            assert_eq!(
                OPEN_CLASS_WORDS.get(word),
                Some(kind),
                "OPEN_CLASS_WORDS entry {word:?} did not resolve to its own value"
            );
        }
        for (word, senses) in &AMBIGUOUS_WORDS {
            // `Sense` holds a fn pointer and has no `PartialEq`, so identity of
            // the borrowed slice is the equality that matters here.
            let resolved = AMBIGUOUS_WORDS
                .get(word)
                .unwrap_or_else(|| panic!("AMBIGUOUS_WORDS entry {word:?} did not resolve"));
            assert!(
                std::ptr::eq(*resolved, *senses),
                "AMBIGUOUS_WORDS entry {word:?} resolved to a different sense table"
            );
        }
    }

    #[test]
    fn phf_iteration_visits_every_entry() {
        // The loops above are only as strong as their trip count: an empty or
        // truncated iterator would make them pass vacuously. `len` is derived
        // from the compile-time entry count rather than from iteration, so it
        // is an independent witness that the walk was complete.
        assert_eq!(FUNCTION_WORDS.into_iter().count(), FUNCTION_WORDS.len());
        assert_eq!(OPEN_CLASS_WORDS.into_iter().count(), OPEN_CLASS_WORDS.len());
        assert_eq!(AMBIGUOUS_WORDS.into_iter().count(), AMBIGUOUS_WORDS.len());
    }

    #[test]
    fn expanded_open_class_and_ambiguous_prose_coverage() {
        let lexicon = SeedOpenClassLexicon::new();

        assert!(
            SeedOpenClassLexicon::word_count() >= 400,
            "expected expanded open-class vocabulary (>= 400), got {}",
            SeedOpenClassLexicon::word_count()
        );
        assert_eq!(lexicon.classify("fox"), PosClass::Open(OpenClassKind::Noun));
        assert_eq!(
            lexicon.classify("jumps"),
            PosClass::Open(OpenClassKind::Verb)
        );
        assert_eq!(
            lexicon.classify("brown"),
            PosClass::Open(OpenClassKind::Adjective)
        );
        assert_eq!(
            lexicon.classify("always"),
            PosClass::Open(OpenClassKind::Adverb)
        );

        let source = "Time flies like an arrow fruit flies like a banana";
        let spans = [
            (0, 4),
            (5, 10),
            (11, 15),
            (16, 18),
            (19, 24),
            (25, 30),
            (31, 36),
            (37, 41),
            (42, 43),
            (44, 50),
        ];
        let classes = contextual_classes(source, &spans);
        assert_eq!(classes[0], PosClass::Open(OpenClassKind::Noun)); // Time
        assert_eq!(classes[1], PosClass::Open(OpenClassKind::Verb)); // flies (after noun subject)
        assert_eq!(classes[4], PosClass::Open(OpenClassKind::Noun)); // arrow
        assert_eq!(classes[9], PosClass::Open(OpenClassKind::Noun)); // banana

        assert_eq!(
            contextual_classes("the fast brown fox", &[(0, 3), (4, 8), (9, 14), (15, 18)]),
            vec![
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Adjective),
                PosClass::Open(OpenClassKind::Adjective),
                PosClass::Open(OpenClassKind::Noun),
            ]
        );
        assert_eq!(
            contextual_classes(
                "I answer questions for the answer",
                &[(0, 1), (2, 8), (9, 18), (19, 22), (23, 26), (27, 33)]
            ),
            vec![
                PosClass::Function(FunctionKind::Pronoun),
                PosClass::Open(OpenClassKind::Verb),
                PosClass::Open(OpenClassKind::Noun),
                PosClass::Function(FunctionKind::Preposition),
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Noun),
            ]
        );
        assert_eq!(
            contextual_classes(
                "The fruit flies are small",
                &[(0, 3), (4, 9), (10, 15), (16, 19), (20, 25)]
            ),
            vec![
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Noun),
                PosClass::Open(OpenClassKind::Noun),
                PosClass::Function(FunctionKind::Auxiliary),
                PosClass::Open(OpenClassKind::Adjective),
            ]
        );
        assert_eq!(
            contextual_classes(
                "a light pack helps the work and we play",
                &[
                    (0, 1),
                    (2, 7),
                    (8, 12),
                    (13, 18),
                    (19, 22),
                    (23, 27),
                    (28, 31),
                    (32, 34),
                    (35, 39)
                ]
            ),
            vec![
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Adjective),
                PosClass::Open(OpenClassKind::Noun),
                PosClass::Open(OpenClassKind::Verb),
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Noun),
                PosClass::Function(FunctionKind::Conjunction),
                PosClass::Function(FunctionKind::Pronoun),
                PosClass::Open(OpenClassKind::Verb),
            ]
        );
    }

    #[test]
    fn contextual_morphology_fallback_respects_exceptions_and_precedence() {
        let source = "The friendly fox quietly compiles deterministic abstractions for reliability and was refactoring zqxwvut";
        let spans = [
            (0, 3),
            (4, 12),
            (13, 16),
            (17, 24),
            (25, 33),
            (34, 47),
            (48, 60),
            (61, 64),
            (65, 76),
            (77, 80),
            (81, 84),
            (85, 96),
            (97, 104),
        ];
        let classes = contextual_classes(source, &spans);
        assert_eq!(classes[0], PosClass::Function(FunctionKind::Article));
        assert_eq!(classes[1], PosClass::Open(OpenClassKind::Adjective)); // friendly (-ly adj exception)
        assert_eq!(classes[2], PosClass::Open(OpenClassKind::Noun)); // fox
        assert_eq!(classes[3], PosClass::Open(OpenClassKind::Adverb)); // quietly (-ly adverb)
        assert_eq!(classes[5], PosClass::Open(OpenClassKind::Adjective)); // deterministic (-ic)
        assert_eq!(classes[6], PosClass::Open(OpenClassKind::Noun)); // abstractions (-tions)
        assert_eq!(classes[8], PosClass::Open(OpenClassKind::Noun)); // reliability (-ity)
        assert_eq!(classes[11], PosClass::Open(OpenClassKind::Verb)); // was refactoring (Aux + -ing)
        assert_eq!(classes[12], PosClass::Content); // zqxwvut (unknown stem)

        assert_eq!(
            contextual_classes("the belly rally", &[(0, 3), (4, 9), (10, 15)]),
            vec![
                PosClass::Function(FunctionKind::Article),
                PosClass::Open(OpenClassKind::Noun),
                PosClass::Content,
            ]
        );
        assert_eq!(
            contextual_classes(
                "The chapel is sacred and we apply our reply",
                &[
                    (0, 3),
                    (4, 10),
                    (11, 13),
                    (14, 20),
                    (21, 24),
                    (25, 27),
                    (28, 33),
                    (34, 37),
                    (38, 43)
                ]
            ),
            vec![
                PosClass::Function(FunctionKind::Article),
                PosClass::Content,
                PosClass::Function(FunctionKind::Auxiliary),
                PosClass::Open(OpenClassKind::Adjective),
                PosClass::Function(FunctionKind::Conjunction),
                PosClass::Function(FunctionKind::Pronoun),
                PosClass::Open(OpenClassKind::Verb),
                PosClass::Function(FunctionKind::Determiner),
                PosClass::Content,
            ]
        );
    }

    #[test]
    fn regular_verb_conjugations_resolve_from_known_stems() {
        for verb in [
            "twinkle",
            "twinkles",
            "twinkled",
            "twinkling",
            "animate",
            "animates",
            "animated",
            "animating",
            "embrace",
            "embraces",
            "embraced",
            "embracing",
            "caress",
            "caresses",
            "caressed",
            "caressing",
            "submit",
            "submits",
            "submitted",
            "submitting",
            "marked",
            "marking",
            "admire",
            "admires",
            "admired",
            "admiring",
            "try",
            "tries",
            "tried",
            "trying",
            "stopped",
            "stopping",
            "walked",
            "walking",
        ] {
            assert_eq!(
                seed_classify(verb),
                PosClass::Open(OpenClassKind::Verb),
                "expected {verb:?} to classify as Verb"
            );
        }

        // Ambiguous noun/verb stems stay Content in SeedOpenClassLexicon.
        assert_eq!(seed_classify("mark"), PosClass::Content);
        assert_eq!(seed_classify("stop"), PosClass::Content);
        assert_eq!(seed_classify("walk"), PosClass::Content);

        // Explicit non-verb entries, -ed adjective exceptions, and -eed false
        // positives (`seed` != `see + d`) must not be classified as verbs.
        assert_eq!(seed_classify("sacred"), PosClass::Content);
        assert_eq!(seed_classify("buildings"), PosClass::Content);
        assert_eq!(seed_classify("seed"), PosClass::Content);
        assert_eq!(seed_classify("feed"), PosClass::Content);
        assert_eq!(seed_classify("earnings"), PosClass::Content);
        assert_eq!(seed_classify("belongings"), PosClass::Content);
    }

    #[test]
    fn quoted_mention_vs_utterance_preserves_verb_and_distinguishes_syntactic_roles() {
        use colorful_core::{Span, SyntacticRole, SyntacticSpan};

        let fixture = include_str!("../fixtures/quoted-mention-vs-utterance.txt");
        let mut lines = fixture.lines();
        let mention_line = lines.next().expect("mention line");
        let utterance_line = lines.next().expect("utterance line");

        // Line 1: “Signalled” is orange.
        let signalled_start = mention_line.find("Signalled").expect("Signalled");
        let signalled_end = signalled_start + "Signalled".len();
        let mention_quote_end = mention_line.find('”').expect("closing quote") + '”'.len_utf8();
        let mention_tree = Tree::document(vec![Node::Sentence {
            span: Span::new(0, mention_line.len()),
            parts: vec![
                Node::Punct {
                    span: Span::new(0, '“'.len_utf8()),
                },
                Node::Word {
                    span: Span::new(signalled_start, signalled_end),
                },
                Node::Punct {
                    span: Span::new(signalled_end, mention_quote_end),
                },
                Node::Word {
                    span: Span::new(mention_quote_end + 1, mention_quote_end + 3),
                },
                Node::Word {
                    span: Span::new(mention_quote_end + 4, mention_line.len() - 1),
                },
                Node::Punct {
                    span: Span::new(mention_line.len() - 1, mention_line.len()),
                },
            ],
        }]);

        let annotator = ContextualOpenClassAnnotator::default();
        let mention_tokens = annotator.annotate(mention_line, &mention_tree);
        let signalled_token = mention_tokens
            .iter()
            .find(|tok| tok.span == Span::new(signalled_start, signalled_end))
            .expect("Signalled token");
        assert_eq!(
            signalled_token.class,
            PosClass::Open(OpenClassKind::Verb),
            "inner quoted word must retain lexical Verb"
        );
        let mention_roles = annotator.annotate_syntactic_roles(mention_line, &mention_tree);
        assert_eq!(
            mention_roles,
            vec![SyntacticSpan {
                span: Span::new(0, mention_quote_end),
                roles: vec![SyntacticRole::Subject, SyntacticRole::Mention],
            }]
        );

        // Line 2: “Run!” shouted the guard.
        let run_start = utterance_line.find("Run").expect("Run");
        let run_end = run_start + "Run".len();
        let bang_end = run_end + 1;
        let utt_quote_end = bang_end + '”'.len_utf8();
        let shouted_start = utterance_line.find("shouted").expect("shouted");
        let shouted_end = shouted_start + "shouted".len();
        let the_start = utterance_line.find("the").expect("the");
        let the_end = the_start + "the".len();
        let guard_start = utterance_line.find("guard").expect("guard");
        let guard_end = guard_start + "guard".len();
        let utterance_tree = Tree::document(vec![
            Node::Sentence {
                span: Span::new(0, utt_quote_end),
                parts: vec![
                    Node::Punct {
                        span: Span::new(0, '“'.len_utf8()),
                    },
                    Node::Word {
                        span: Span::new(run_start, run_end),
                    },
                    Node::Punct {
                        span: Span::new(run_end, bang_end),
                    },
                    Node::Punct {
                        span: Span::new(bang_end, utt_quote_end),
                    },
                ],
            },
            Node::Sentence {
                span: Span::new(shouted_start, utterance_line.len()),
                parts: vec![
                    Node::Word {
                        span: Span::new(shouted_start, shouted_end),
                    },
                    Node::Word {
                        span: Span::new(the_start, the_end),
                    },
                    Node::Word {
                        span: Span::new(guard_start, guard_end),
                    },
                    Node::Punct {
                        span: Span::new(guard_end, utterance_line.len()),
                    },
                ],
            },
        ]);

        let utterance_tokens = annotator.annotate(utterance_line, &utterance_tree);
        let run_token = utterance_tokens
            .iter()
            .find(|tok| tok.span == Span::new(run_start, run_end))
            .expect("Run token");
        assert_eq!(
            run_token.class,
            PosClass::Open(OpenClassKind::Verb),
            "inner quoted utterance verb must retain lexical Verb"
        );
        let utterance_roles = annotator.annotate_syntactic_roles(utterance_line, &utterance_tree);
        assert_eq!(
            utterance_roles,
            vec![SyntacticSpan {
                span: Span::new(0, utt_quote_end),
                roles: vec![SyntacticRole::Utterance],
            }]
        );
    }

    #[test]
    fn syntactic_roles_cover_nested_coordinated_modal_object_and_malformed_quotes() {
        use colorful_core::{Span, SyntacticRole, SyntacticSpan};

        let annotator = ContextualOpenClassAnnotator::default();
        let make_tree = |source: &str, tokens: Vec<(usize, usize, bool)>| {
            let parts = tokens
                .into_iter()
                .map(|(start, end, is_word)| {
                    let span = Span::new(start, end);
                    if is_word {
                        Node::Word { span }
                    } else {
                        Node::Punct { span }
                    }
                })
                .collect();
            Tree::document(vec![Node::Sentence {
                span: Span::new(0, source.len()),
                parts,
            }])
        };

        // Coordinated mentions + straight quotes: "And" and "or" are conjunctions.
        let coord = "\"And\" and \"or\" are conjunctions.";
        let coord_tree = make_tree(
            coord,
            vec![
                (0, 1, false),
                (1, 4, true),
                (4, 5, false),
                (6, 9, true),
                (10, 11, false),
                (11, 13, true),
                (13, 14, false),
                (15, 18, true),
                (19, 31, true),
                (31, 32, false),
            ],
        );
        assert_eq!(
            annotator.annotate_syntactic_roles(coord, &coord_tree),
            vec![
                SyntacticSpan {
                    span: Span::new(0, 5),
                    roles: vec![SyntacticRole::Subject, SyntacticRole::Mention],
                },
                SyntacticSpan {
                    span: Span::new(10, 14),
                    roles: vec![SyntacticRole::Subject, SyntacticRole::Mention],
                },
            ]
        );

        // Modal + be + single quotes: 'Go!' can be a verb.
        let modal = "'Go!' can be a verb.";
        let modal_tree = make_tree(
            modal,
            vec![
                (0, 1, false),
                (1, 3, true),
                (3, 4, false),
                (4, 5, false),
                (6, 9, true),
                (10, 12, true),
                (13, 14, true),
                (15, 19, true),
                (19, 20, false),
            ],
        );
        assert_eq!(
            annotator.annotate_syntactic_roles(modal, &modal_tree),
            vec![SyntacticSpan {
                span: Span::new(0, 5),
                roles: vec![SyntacticRole::Subject, SyntacticRole::Mention],
            }]
        );

        // Reporting clause before quote + nested curly quotes: She said, “The ‘runs’ has four.”
        let nested = "She said, “The ‘runs’ has four.”";
        let oq = nested.find('“').unwrap();
        let oq_end = oq + '“'.len_utf8();
        let sq = nested.find('‘').unwrap();
        let sq_end = sq + '‘'.len_utf8();
        let sc = nested.find('’').unwrap();
        let sc_end = sc + '’'.len_utf8();
        let cq = nested.find('”').unwrap();
        let cq_end = cq + '”'.len_utf8();
        let nested_tree = make_tree(
            nested,
            vec![
                (0, 3, true),
                (4, 8, true),
                (8, 9, false),
                (oq, oq_end, false),
                (oq_end, oq_end + 3, true),
                (sq, sq_end, false),
                (sq_end, sc, true),
                (sc, sc_end, false),
                (sc_end + 1, sc_end + 4, true),
                (sc_end + 5, sc_end + 9, true),
                (cq - 1, cq, false),
                (cq, cq_end, false),
            ],
        );
        assert_eq!(
            annotator.annotate_syntactic_roles(nested, &nested_tree),
            vec![
                SyntacticSpan {
                    span: Span::new(oq, cq_end),
                    roles: vec![SyntacticRole::Utterance],
                },
                SyntacticSpan {
                    span: Span::new(sq, sc_end),
                    roles: vec![SyntacticRole::Mention],
                },
            ]
        );

        // Object mention: She erased “Go”.
        let obj = "She erased “Go”.";
        let oq2 = obj.find('“').unwrap();
        let cq2 = obj.find('”').unwrap();
        let obj_tree = make_tree(
            obj,
            vec![
                (0, 3, true),
                (4, 10, true),
                (oq2, oq2 + '“'.len_utf8(), false),
                (oq2 + '“'.len_utf8(), cq2, true),
                (cq2, cq2 + '”'.len_utf8(), false),
                (cq2 + '”'.len_utf8(), obj.len(), false),
            ],
        );
        assert_eq!(
            annotator.annotate_syntactic_roles(obj, &obj_tree),
            vec![SyntacticSpan {
                span: Span::new(oq2, cq2 + '”'.len_utf8()),
                roles: vec![SyntacticRole::Mention],
            }]
        );

        // Empty and unclosed quotes produce no syntactic spans.
        let empty = "“” “unclosed";
        let empty_tree = make_tree(
            empty,
            vec![
                (0, 3, false),
                (3, 6, false),
                (7, 10, false),
                (10, empty.len(), true),
            ],
        );
        assert!(annotator
            .annotate_syntactic_roles(empty, &empty_tree)
            .is_empty());

        // Same-delimiter nested curly quotes + non-clause-initial mention before linking verb.
        let same_nested = "A quick “a “b” c” is rare.";
        let q1 = same_nested.find('“').unwrap();
        let q2 = same_nested[q1 + 3..].find('“').unwrap() + q1 + 3;
        let q3 = same_nested.find('”').unwrap();
        let q4 = same_nested[q3 + 3..].find('”').unwrap() + q3 + 3;
        let same_nested_tree = make_tree(
            same_nested,
            vec![
                (0, 1, true),
                (2, 7, true),
                (q1, q1 + 3, false),
                (q1 + 3, q1 + 4, true),
                (q2, q2 + 3, false),
                (q2 + 3, q2 + 4, true),
                (q3, q3 + 3, false),
                (q3 + 4, q3 + 5, true),
                (q4, q4 + 3, false),
                (q4 + 4, q4 + 6, true),
                (q4 + 7, q4 + 11, true),
                (same_nested.len() - 1, same_nested.len(), false),
            ],
        );
        let same_nested_roles = annotator.annotate_syntactic_roles(same_nested, &same_nested_tree);
        assert_eq!(same_nested_roles.len(), 2);
        assert_eq!(same_nested_roles[0].roles, vec![SyntacticRole::Mention]);
        assert_eq!(same_nested_roles[1].roles, vec![SyntacticRole::Mention]);

        // Imperative-exclamation guard branches: period, non-verb ambiguous, unknown word.
        let non_bang = "Run. Fast! Xyzzy!";
        let non_bang_tree = Tree::document(vec![
            Node::Sentence {
                span: Span::new(0, 4),
                parts: vec![
                    Node::Word {
                        span: Span::new(0, 3),
                    },
                    Node::Punct {
                        span: Span::new(3, 4),
                    },
                ],
            },
            Node::Sentence {
                span: Span::new(5, 10),
                parts: vec![
                    Node::Word {
                        span: Span::new(5, 9),
                    },
                    Node::Punct {
                        span: Span::new(9, 10),
                    },
                ],
            },
            Node::Sentence {
                span: Span::new(11, 17),
                parts: vec![
                    Node::Word {
                        span: Span::new(11, 16),
                    },
                    Node::Punct {
                        span: Span::new(16, 17),
                    },
                ],
            },
        ]);
        let non_bang_tokens = annotator.annotate(non_bang, &non_bang_tree);
        assert_eq!(non_bang_tokens[0].class, PosClass::Content);
        assert_eq!(non_bang_tokens[2].class, PosClass::Content);
        assert_eq!(non_bang_tokens[4].class, PosClass::Content);
    }
}
