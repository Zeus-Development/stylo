# Viper's Stylo fork: patch ledger

This repository is a fork of [Stylo](https://github.com/servo/stylo) kept by
the Viper project. Its `viper/*` branches carry a small set of patches on top
of exact Stylo release commits; `main` and every other branch follow upstream
unchanged. Viper builds the Stylo crates (servo mode only) from one exact
commit of a `viper/*` branch, through Cargo `[patch.crates-io]` entries.

This file is the canonical ledger of those patches. It holds the verified
base of every crate Viper takes from the fork, one row and one section per
patch, the fork-side rebase procedure and the rebase log. Viper's own record
of the fork (how the pin moves, the gate that checks it, the cargo-deny
exception and the licence obligations) is its ADR 0017, "The Stylo fork".

## Rules

- **Branches.** One long-lived branch per Stylo release, `viper/stylo-<version>`,
  created at the release's tag commit, or, for `viper/stylo-0.22.0`, at the
  last commit of `viper/servo-arc-provenance`, so that its reviewed commits
  keep their hashes. A `viper/*` branch is never force-pushed, and never
  deleted while any Viper revision pins a commit on it.
- **Markers.** Every changed hunk carries `VIPER-PATCH(<id>)` in a comment
  (`//` in Rust, `#` in TOML and Python), with `<id>` matching `[a-z0-9-]+`
  and naming a row of the ledger below. The comment states the soundness
  problem, or the Chrome behaviour matched, and why upstream differs, with a
  specification or Chromium link where one exists. Viper's gate step
  `stylo-fork` fails when the set of marker ids in the pinned checkout
  differs from the set of ledger ids.
- **Size.** Each patch is small (target at most 100 changed code lines) and
  self-contained, one commit per patch where possible.
- **Tests.** Every patch has tests in the fork (listed in its section) and a
  proof in Viper's gate: Miri on Viper's `viper-style` under both aliasing
  models, or named tests that must pass in the gate's run.
- **Upstream.** The `servo-arc-*` patches are never offered upstream. A
  generic patch may be offered later; nothing goes to any Servo repository
  without the Viper owner's go-ahead for that specific draft.
- **Licences.** Modified MPL-2.0 files keep their MPL headers; `servo_arc`
  stays `MIT OR Apache-2.0`. The licence files are unchanged.
- **Commits.** Patch commits name their id in the subject (`(VIPER-PATCH)`)
  and use the Viper owner's GitHub noreply identity.

## Base

`viper/stylo-0.22.0` is based on Stylo commit
`34d25f741765a0bdb894f8271852e633299352d8` ("Bump stylo to 0.22.0, and more
(#473)", tag `v0.22.0`). Each crate Viper takes from the fork was verified
against its published crate: `servo_arc` and `selectors` on 2026-10-11,
the other nine on 2026-10-12, when Stylo itself entered Viper's graph:

| Crate | Published `.crate` SHA-256 (equals the crates.io index `cksum`) | `.cargo_vcs_info.json` `path_in_vcs` | Sources compared with the commit's directory |
| --- | --- | --- | --- |
| `servo_arc` 0.5.0 | `b4eceb519ec34d8290aaf6e46f435102f2bfa63f22b05a144fb16ab266d3b198` | `servo_arc` | identical: `lib.rs`, the licence files, `Cargo.toml.orig` = `servo_arc/Cargo.toml`, `README.md` = the root `README.md` (`readme = "../README.md"`) |
| `selectors` 0.41.0 | `8322aebea94a6cc288ff884e8a49bdbceef60206c400c6c46d22e62fc4fd91a6` | `selectors` | identical: every source file, `README.md`, `CHANGES.md`, `Cargo.toml.orig` = `selectors/Cargo.toml` |
| `stylo` 0.22.0 | `7a255e46af2478628c48daab3774090caabd7812b1dd3ca98801c2b9c53491ed` | `style` | identical: all 313 other files (sources, the mako templates, the vendored Python wheels), `Cargo.toml.orig` = `style/Cargo.toml` |
| `stylo_traits` 0.22.0 | `645d6bfe40eb6e86ebe9f2d2adadcbced41bfa96175de7cb13d4d178d27bc83d` | `style_traits` | identical, `Cargo.toml.orig` = `style_traits/Cargo.toml`, `README.md` = the root `README.md` |
| `stylo_atoms` 0.22.0 | `ee1771588fd747ef16f8b1990061b6f37c7d3251a0f9b74f405a44c0c5fb8966` | `stylo_atoms` | identical, `Cargo.toml.orig` = `stylo_atoms/Cargo.toml`, `README.md` = the root `README.md` |
| `stylo_dom` 0.22.0 | `9febcb03f2b669ef06b3e8a5209e6280971ed55cecf83fbf3c0562fcf2aa2ec6` | `stylo_dom` | identical, `Cargo.toml.orig` = `stylo_dom/Cargo.toml`, `README.md` = the root `README.md` |
| `stylo_static_prefs` 0.22.0 | `6767c48a1590461db79f8b434ccc5a2d65600a3b716751f7999b35ccead1e024` | `stylo_static_prefs` | identical, `Cargo.toml.orig` = `stylo_static_prefs/Cargo.toml`, `README.md` = the root `README.md` |
| `stylo_malloc_size_of` 0.22.0 | `83ed69d55ee907599f093221004a28371925236f09f20961963020abf38bab6a` | `malloc_size_of` | identical, `Cargo.toml.orig` = `malloc_size_of/Cargo.toml` |
| `stylo_derive` 0.22.0 | `4ee5c550c2e00a0b3c046bef84a9ee217e04e7c014142eeb96f9e48781c5cfd3` | `style_derive` | identical, `Cargo.toml.orig` = `style_derive/Cargo.toml`, `README.md` = the root `README.md` |
| `to_shmem` 0.6.0 | `bbf077da8dd01cc18453bd7d9bc3a945c262f5f344562e5f6deb3914b4dd6f14` | `to_shmem` | identical, `Cargo.toml.orig` = `to_shmem/Cargo.toml` |
| `to_shmem_derive` 0.2.0 | `0f8e91a023810fd2019648410d00eea13a71f21d849e71d6d9ed936fb8061174` | `to_shmem_derive` | identical, `Cargo.toml.orig` = `to_shmem_derive/Cargo.toml` |

Every `.cargo_vcs_info.json` names commit `34d25f741…`. In every crate the
only other files are generated at packaging time and have no counterpart in
git: the normalized `Cargo.toml`, `Cargo.lock` and `.cargo_vcs_info.json`.
`servo_arc` (`servo-arc-*`), `selectors` (`selectors-attr-flag-hook`),
since Viper's V10a part 3a `stylo` (`element-data-checked`,
`dom-apis-local-name`, and from part 3b to STY-FORK-1 `chrome-attr-s-flag`) and, since
part 3b, `stylo_static_prefs` (`chrome-prefs`) are patched on this branch,
and since part 4 `stylo_traits` (`owned-slice-into-raw`); Viper's V10b
part 1 adds `style-struct-arc-borrow`, `stylesheet-contents-arc`,
`rule-tree-raw-box` and `thread-cache-miri-root` to `stylo` and
`has-subtree-iterative` to `selectors`; Viper's V10b part 3 adds
`matches-simple-selector-inline` to `selectors`; Viper's V10b part 4a adds
`chrome-dom-api-pseudos` to `stylo` and `selectors-compound-is-alias` to
`selectors`; Viper's V10b-6 adds `chrome-value-parsing` to `stylo` and
`stylo_atoms` (its `static_atoms.txt`, which has no comment syntax, so the
patch's marker sits beside the `atom!("scripting")` that uses the new atom)
and `chrome-layout-properties` to `stylo`; Viper's V10b-4c1 adds
`chrome-selector-names` to `stylo`; Viper's V10b-4c2 adds
`chrome-after-pseudo-element` to `selectors` and `stylo`; Viper's
STY-FORK-1 adds `stylesheet-parse-options` to `stylo` and retires
`chrome-attr-s-flag` (section "Retired patches"); Viper's STY-FORK-2
retires `chrome-value-parsing` for `value-grammar-options` (`stylo`) and
`servo-scripting-media-feature` (`stylo` and `stylo_atoms`, whose marker
now sits beside the `atom!("scripting")`); Viper's STY-FORK-3a adds
`selector-names-hook` to `stylo`, and Viper's STY-FORK-3a2 passes its name
methods the enclosing selector parser; Viper's STY-FORK-DEVICE-1 adds
`servo-device-media-features` to `stylo` and `stylo_atoms` (its five atoms,
whose marker sits beside the `atom!(...)` entries that use them); Viper's
STY-FORK-VA-1 adds `vertical-align-longhand` to `stylo`; Viper's
STY-FORK-3b retires `chrome-selector-names` and
`chrome-after-pseudo-element` (section "Retired patches"), whose two
`selectors` hooks stay as `selectors-after-pseudo-element-hook`; Viper's
STYLO-PIN-B adds `minimum-logical-font-size`, `servo-content-language` (a
proof of upstream's servo behaviour, with no code), `text-autospace-initial`
and `servo-standard-pseudo-elements` to `stylo`, and a third group to
`engine-gates`; Viper's S3-13e3 adds `selectors-host-context` to
`selectors`, `stylo` and `stylo_malloc_size_of`; Viper's
STY-SYSTEM-COLORS-1 adds `system-color-palette` to `stylo`; Viper's
STYLO-PIN-C adds `servo-scrollbars-margin-trim`, `servo-paged-media` and
`pseudo-element-hooks` to `stylo`; Viper's STYLO-PIN-D adds
`servo-remaining-media-features` to `stylo` and `stylo_atoms`, and
`registered-pseudo-elements` to `stylo`; Viper's STYLO-PIN-E adds
`servo-math-display`, `servo-math-fonts`, `servo-preserve-spaces`,
`servo-filter-url`, `text-spacing-trim-longhand` and `unknown-properties`
to `stylo`; Viper's STYLE-THREAD-CACHES-IDLE-1 retires
`thread-cache-miri-root` for `thread-cache-release` (`stylo`); Viper's
STYLE-FIRST-PASS-COST-1 adds `sharing-parent-index` and
`eager-pseudo-skip` to `stylo`; Viper's
CSSOM-STYLE-WRITE-COST-1 adds `shorthand-early-out` to `stylo`.
The other four directories equal the base commit's. V10b part 4a pins no new
crate; on 2026-10-15 it checked the two crates it patches again, as above:
the `.crate` SHA-256 of `selectors` 0.41.0 and `stylo` 0.22.0 still equals
the index `cksum`, both `.cargo_vcs_info.json` name `34d25f741…`, and the
unpacked sources equal the commit's `selectors` and `style` directories
apart from the packaging files.

## Ledger

| Id | Crates and files | Reason | Viper proof | Upstream status | Added by (Viper PR) | Lines (code / tests) |
| --- | --- | --- | --- | --- | --- | --- |
| `servo-arc-provenance` | `servo_arc`: `lib.rs`; detail in [`servo_arc/PATCHES.md`](servo_arc/PATCHES.md) | Soundness: refcount access and thin-arc construction without the allocation's provenance (servo/stylo#299, #210); undefined behaviour under both of Miri's aliasing models | `miri` | Never offered (owner decision) | Viper PR #21 (V5b-SERVO-ARC), tests in #22 | 90 / 124 |
| `servo-arc-header-slice` | `servo_arc`: `lib.rs`; detail in [`servo_arc/PATCHES.md`](servo_arc/PATCHES.md) | Soundness: `HeaderSlice` reaches its items through a reference to the sized struct (servo/stylo#210); undefined behaviour under Stacked Borrows | `miri` | Never offered (owner decision) | Viper PR #43 (V10a part 1) | 13 / 137 |
| `selectors-attr-flag-hook` | `selectors`: `parser.rs` | Chrome match: a `Parser` hook, `parse_case_sensitive_attribute_flag`, lets a parser refuse the `s` attribute flag while parsing, so `[a=b s]` fails as a parse error of that selector and a forgiving list (`:is()`, `:where()`) drops just that item; Chrome 154 rejects the flag (Viper's selector goldens `attr-flag-s`, `attr-flag-s-nested`, `attr-flag-s-forgiving`); upstream accepts it and has no hook | `viper-style::api fork_patches::attr_flag_hook_rejects_s_while_parsing`, `viper-style::api fork_patches::attr_flag_hook_lets_forgiving_lists_drop_the_item` | Candidate; draft to the owner first | Viper PR #47 (V10a part 2) | 25 / 57 |
| `element-data-checked` | `stylo`: `data.rs` | Soundness: `ElementDataWrapper::borrow` and `borrow_mut` are safe functions that hand out `&ElementData` and `&mut ElementData` from an `UnsafeCell`, and upstream checks the borrow flag only under `debug_assertions`, so a release build lets safe code alias `&mut`; the flag is now checked in every build, and `try_borrow`/`try_borrow_mut` report a conflict | `viper-style::api fork_patches::element_data_checked_try_borrow_mut_refuses_a_second_borrow` | Candidate; draft to the owner first | Viper V10a part 3a | 47 / 23 |
| `chrome-prefs` | `stylo_static_prefs`: `preferences.toml`, `src/lib.rs` (its test) | Chrome match: compiled defaults instead of run-time preferences, each justified by a Viper test: `layout.threads` 0 (no style thread pool; Viper styles sequentially), `layout.css.has-selector.enabled`, `layout.css.nth-child-of.enabled` and `layout.grid.enabled` true (Chrome 154 parses `:has()`, `:nth-child(An+B of S)` and `display: grid` in stylesheets; upstream's servo defaults refuse them); since Viper V13b part 2f1 also `layout.writing-mode.enabled` and `layout.css.grid-template-subgrid-value.enabled` true (Chrome 154 computes `writing-mode` and the `subgrid` value of `grid-template-columns` and `-rows`; upstream's servo defaults drop both declarations); Viper V10b-6's `layout.container-queries.enabled` moved to `servo-container-queries` in Viper V10b-10a | `viper-style::api fork_patches::chrome_prefs_defaults`, and `fork_patches::chrome_prefs_writing_mode_and_subgrid_compute` | Chrome-specific; not offered | Viper V10a part 3b; extended by Viper V13b part 2f1 and V10b-6 | 27 / 5 |
| `dom-apis-local-name` | `stylo`: `dom_apis.rs` | Chrome match and consistency: `query_selector`'s fast paths for a lone or rightmost type selector compared `TElement::local_name` for equality, while selector matching asks `Element::has_local_name`; both spots now ask `has_local_name`, so Viper's ASCII case-insensitive names of non-HTML elements hold there too (Chrome 154 matches `foreignobject` and `foreignObject` against SVG's `foreignObject`; Viper's selector goldens `svg-lower-case-name`, `svg-upper-case-name`) | `viper-style::api fork_patches::dom_apis_local_name_matches_mixed_case_svg_names`, and the selector golden suite through `dom_apis` | Candidate; draft to the owner first | Viper V10a part 3a | 17 / 0 |
| `chrome-font-size-precision` | `stylo`: `values/specified/font.rs` | Chrome match: computed font sizes stay exact in servo builds (Chrome 154: `1.17em` of 16px is 18.72px, `smaller` of 16px is 13.3333px); upstream quantizes them to 10 bits of precision, as Gecko does (18.7188px, 13.3281px), which also shifts the em lengths and line heights derived from them (Viper's computed-value goldens `ua-structure-font-size`, `cascade-inherit-font-size`); Gecko builds still quantize | `viper-style::cascade fork_patches::chrome_font_size_precision`, and the computed-value golden suite | Chrome-specific; not offered | Viper V10a part 4 | 11 / 0 |
| `chrome-display-ruby` | `stylo`: `values/specified/box.rs` | Chrome match: servo builds parse and report `display: ruby` and `ruby-text` (Chrome 154 gives them to `ruby` and `rt` and reports them; Viper's golden `ua-text-display`), and a blockified ruby serializes as `block ruby`; upstream has them in Gecko builds only. The other internal ruby values, which Chrome refuses, and the Gecko ruby style adjustments stay Gecko-only | `viper-style::cascade fork_patches::chrome_display_ruby`, and the computed-value golden suite | Chrome-specific; not offered | Viper V10a part 4 | 19 / 43 |
| `owned-slice-into-raw` | `stylo_traits`: `owned_slice.rs` | Soundness: `From<Box<[T]>> for OwnedSlice` took the pointer with `as_mut_ptr()` and then moved the box into `mem::forget`, which under Stacked Borrows invalidates the pointer, so every later access was undefined behaviour (Miri reports it for any `calc()` expression Stylo parses, such as the one in Viper's user-agent sheet); `Box::into_raw` hands the allocation over without the move | `miri` (Viper's `viper-style` library tests parse its user-agent sheet under both models) | Candidate; draft to the owner first | Viper V10a part 4 | 12 / 13 |
| `style-struct-arc-borrow` | `stylo`: `properties/properties.mako.rs` | Soundness: `StyleStructRef::Borrowed` held a `&T` to a style struct, and `StyleStructRef::build` rebuilt its `Arc` with `Arc::from_raw_addrefed`; a reference to the struct grants no access to the refcount in front of it, so the first restyle was undefined behaviour under both of Miri's aliasing models. The builder now keeps `ArcBorrow`s from servo's new `ComputedValuesInner::borrow_<struct>()` (`Arc::borrow_arc`) | `miri` (Viper's `viper-style` library tests restyle documents under both models) | Candidate; draft to the owner first (Gecko's `ComputedValues` would need the same accessor) | Viper V10b part 1 | 34 / 0 |
| `stylesheet-contents-arc` | `stylo`: `stylesheets/stylesheet.rs`, `stylist.rs` | Soundness: `CascadeData::collect_applicable_media_query_results_into` rebuilt a stylesheet's contents `Arc` with `Arc::from_raw_addrefed` from the `&StylesheetContents` of `StylesheetInDocument::contents`, undefined behaviour under both models whenever a stylist is flushed. `StylesheetInDocument` gains `contents_arc`, which servo's `Stylesheet` and `DocumentStyleSheet` answer with `Arc::borrow_arc`; the provided default keeps upstream's assumption for other implementors | `miri` | Candidate; draft to the owner first | Viper V10b part 1 | 43 / 0 |
| `rule-tree-raw-box` | `stylo`: `rule_tree/unsafe_box.rs`, `rule_tree/core.rs` | Soundness: the rule tree's `UnsafeBox` wrapped `ManuallyDrop<Box<T>>` and was copied with `ptr::read`, and `RuleNode::push_on_free_list` stored a pointer cast from `&RuleNode` that `swap_free_list_and_gc` later freed with `Box::from_raw`: undefined behaviour under both models. `UnsafeBox` now holds the pointer from `Box::into_raw`, and the free list stores that pointer | `miri` | Candidate; draft to the owner first | Viper V10b part 1 | 46 / 52 |
| `has-subtree-iterative` | `selectors`: `matching.rs` | Robustness and Chrome match: `matches_relative_selector_subtree`, the `:has()` subtree search, called itself once per tree level, so `:has()` on a document tens of thousands of levels deep overflowed the stack and aborted the process (`html:has(span)` at depth 50,000), where Chrome 154 answers; the walk is now iterative with the same order, selector flags and early return | `viper-style::api deep_trees_are_walked_without_recursion` | Candidate; draft to the owner first | Viper V10b part 1 | 31 / 0 |
| `matches-simple-selector-inline` | `selectors`: `matching.rs` | Performance: `matches_simple_selector` is `#[inline(always)]`. It has two callers, the loops over a compound's simple selectors in `matches_compound_selector` (selector matching) and in `matches_compound_selector_from` (Stylo's invalidation). The optimizer merges it into its caller only while one of the two is reachable for an element type; once an embedder uses both (Viper's incremental restyle makes the invalidation reachable for its element), the function stays out of line and every simple selector costs a call: measured against Viper's build before on a Linux bench host, `querySelectorAll` of 20 selectors over 10,000 elements ran 3.86% more instructions and took 1.034 to 1.037 times as long, and a restyle from scratch of 10,000 elements with 50 rules ran 2.85% more and took 1.033. With the attribute the function is part of both callers again: the queries run 1.58% fewer instructions than before the invalidation was reachable and take 0.990 to 0.994, the restyle runs the same instructions within 0.02% and takes 1.007 to 1.022 (40 pairs each, two builds). An `#[inline]` hint is not enough (the build is unchanged). No behaviour changes | `viper-style::selector_goldens selector_suite_matches_chrome_goldens` (behaviour kept); the paired measurement in Viper's `viper-style` README (the effect) | Candidate; draft to the owner first | Viper V10b part 3 | 8 / 0 |
| `selectors-compound-is-alias` | `selectors`: `parser.rs` | Chrome match: a `Parser` hook, `parse_compound_is_alias`, names an alias of `:is()` whose argument is a non-empty, non-forgiving, comma-separated list of compound selectors, as Chrome 154's legacy `:-webkit-any()` takes (Viper's selector goldens `names-webkit-any-list`, `names-webkit-any-complex`, `names-webkit-any-empty`, `names-webkit-any-invalid-item`, `names-webkit-any-in-not`); the existing `is_is_alias` parses the forgiving complex-selector list of `:is()` instead, and upstream has no `:-webkit-any()` | `viper-style::api fork_patches::compound_is_alias_parses_webkit_any` | Candidate; draft to the owner first | Viper V10b part 4a | 45 / 39 |
| `chrome-dom-api-pseudos` | `stylo`: `servo/selector_parser.rs` | Chrome match: three variants for the names Chrome 154's DOM selector APIs accept and servo's parser refuses, which servo's parser builds only for an embedder's `SelectorNames` (`selector-names-hook`; from Viper V10b-4c1 to STY-FORK-3b the retired `chrome-selector-names` built them without a hook): `NonTSPseudoClass::Dir` (the `:dir()` identifier as written), `NonTSPseudoClass::Unmatched` (any other such pseudo-class, holding its serialization) and `PseudoElement::Unmatched`, appended last (`PSEUDO_COUNT` follows it; it serializes as `::-internal-unmatched`, cascades lazily and accepts user-action pseudo-classes after it; since `selector-names-hook` it holds its name, from which what may follow it is decided). Neither pseudo-class has element state | `viper-style::api fork_patches::chrome_dom_api_pseudos_parse_and_match_nothing` | Chrome-specific; not offered | Viper V10b part 4a | 35 / 42 |
| `servo-first-line` | `stylo`: `servo/selector_parser.rs`, `data.rs`, `properties/data.py` | Chrome match: servo mode had no ::first-line; Chrome 154 styles it. `PseudoElement::FirstLine`, the fifth eager pseudo-element (after `FirstLetter`; `EAGER_PSEUDO_COUNT` 5, and `data.rs`'s empty eager array is sized by the count instead of four `None`s), parsed as `::first-line` and the CSS 2 `:first-line`, serialized as `::first-line`, with `is_first_line()` true and the `APPLIES_TO_FIRST_LINE` property restriction. Servo builds also apply `visibility` to the first line, as Blink 154 does (`valid_for_first_line` in `css_properties.json5`) and Gecko does not. The cascade's first-line reparenting was already shared code. Servo has no first-line layout, which is why upstream lacks it (register entry `adr:layout-first-line`) | `viper-style::api fork_patches::servo_first_line_parses_and_restricts`, and the computed-value golden suite (`first-line.html`) | Candidate; draft to the owner first | Viper V10b part 4b2 | 32 / 43 |
| `stack-limit-miri` | `stylo`: `context.rs` | Test tooling: Stylo's stack-depth sanity check assumes a contiguous stack, which Miri does not model. `StackLimitChecker` records the address of a local variable when a thread-local style context is made, and `limit_exceeded`, which Stylo's invalidation calls (`TreeStyleInvalidator`), checks in debug builds that a later local lies within the style thread's stack size of it; under Miri every local is its own allocation at an address of Miri's allocator, so the check failed Viper's incremental-restyle tests under Miri (`distance_to_stack_bottom <= max_allowable_distance`), and `new`'s subtraction could overflow. Under `cfg(miri)` only, `limit_exceeded` returns `false` before its checks and `new` saturates; builds outside Miri are upstream's code | `miri` (Viper's slow Miri run requires its two incremental-restyle tests by name, under both models) | Candidate; draft to the owner first | Viper V13b part 2f1 | 22 / 0 |
| `chrome-layout-properties` | `stylo`: `properties/longhands.toml`, `properties/helpers/animated_properties.mako.rs`, `values/specified/transform.rs`, `values/specified/box.rs` (its test) | Chrome match: servo builds parse `contain`, `backdrop-filter` and `offset-path` (upstream: behind `layout.unimplemented`), `content-visibility` and `transform-box` (upstream: Gecko only; with `content-visibility`'s animation impls, and all five boxes), as Chrome 154 does; their names in `will-change` follow. Viper's layout corpus loses no value with them | `viper-style::api fork_patches::chrome_layout_properties_parse_and_compute`, and viper-layout's `contained_floats_stay_inside_their_box` | Chrome-specific; not offered | Viper V10b-6 | 16 / 24 |
| `selectors-after-pseudo-element-hook` | `selectors`: `parser.rs` | Embedder control: two `Parser` hooks decide what may follow a pseudo-element that is not element-backed in its compound: `valid_after_pseudo_element` (Selectors 4 section 3.6.3 lets each pseudo-element's specification allow pseudo-classes after it beyond the user actions; the default is upstream's rule, a user-action pseudo-class after a pseudo-element that accepts state pseudo-classes, and the tree-structural ones in a pseudo-element tree) and `parse_non_ts_pseudo_class_after_pseudo_element` (a name a parser takes only there; by default `parse_non_ts_pseudo_class`); under the parsing state `CHECK_AFTER_PSEUDO_ELEMENT` what follows parses without upstream's checks and the compound asks the first hook about each simple selector, and about what `:is()`, `:where()` (forgivingly) and `:not()` contain; an `:is()` alias of `selectors-compound-is-alias` is refused there. Servo's `SelectorParser` answers through `selector-names-hook`; upstream has no such hooks | `viper-style::api fork_patches::selector_names_hook_in_stylesheets_and_queries` (Basic's `valid_after` through the hook) | Candidate; draft to the owner first | Viper V10b-4c2 (as part of `chrome-after-pseudo-element`); its own row since Viper STY-FORK-3b | 135 / 73 |
| `servo-display-contents-unboxing` | `stylo`: `style_adjuster.rs` | Chrome match: servo builds apply CSS Display 3 Appendix B, by which `display: contents` computes to `none` on br, wbr, meter, progress, canvas, embed, object, audio, iframe, img, video, frame, frameset, input, textarea and select, on an `svg` whose parent is not an SVG element (or is a `foreignObject`), on SVG elements other than `svg`, `a`, `g`, `use`, `tspan` and `textPath`, and on MathML elements, as Chrome 154 reports (Viper's computed-value golden `display-contents-unboxing-display`); upstream applies the rule in Gecko builds only. The element names come from the local names, which servo's atom set lacks; pseudo-elements keep `contents` | `viper-style::cascade fork_patches::servo_display_contents_unboxing` | Candidate; draft to the owner first | Viper V10b-8 | 67 / 0 |
| `chrome-frames-and-textarea` | `stylo`: `style_adjuster.rs` | Chrome match: servo builds compute `display: block`, `position: static` and `float: none` for every HTML `frame` and `frameset` whatever the author asks, and a `textarea`'s `visible` overflow as `auto` on each axis, as Chrome 154 reports (Viper's computed-value goldens `frameset-display-*`, `overflow-controls-*`); upstream has neither rule | `viper-style::cascade fork_patches::chrome_frames_and_textarea` | Chrome-specific; not offered | Viper V10b-8 | 46 / 0 |
| `line-height-whole-percent` | `stylo`: `values/specified/font.rs` | Chrome match: servo builds compute a percentage `line-height` as the font size times the percentage truncated toward zero to a whole percent, divided by 100 once (`130.5%` of 20px is 26px, `0.5%` is 0px; Viper's computed-value golden `line-height-percent-line-height`); upstream computes the exact percentage | `viper-style::cascade fork_patches::line_height_whole_percent` | Chrome-specific; not offered | Viper V10b-8 | 38 / 23 |
| `line-height-calc-layout-unit` | `stylo`: `values/specified/font.rs` | Chrome match: servo builds resolve a line-height `calc()` that mixes a percentage and a length in 1/64 px, the percentage of the font size truncated to 1/64 px and the result truncated to 1/64 px (`calc(130.5% + 0px)` of 10px is 13.046875px); a `calc()` of lengths only stays exact and one of percentages only is that percentage, as Chrome 154 reports (Viper's computed-value goldens `line-height-calc-line-height`, `line-height-percent-line-height`); upstream keeps the exact value | `viper-style::cascade fork_patches::line_height_calc_layout_unit` | Chrome-specific; not offered | Viper V10b-8 | 55 / 16 |
| `stylesheet-parse-options` | `stylo`: `stylesheets/parse_options.rs` (new), `stylesheets/mod.rs`, `parser.rs`, `selector_parser.rs`, `servo/selector_parser.rs`, `stylesheets/stylesheet.rs`, `properties/declaration_block.rs`, `stylesheets/rule_parser.rs`, `stylesheets/supports_rule.rs`, `stylesheets/scope_rule.rs` (until STY-FORK-3b, also the struct literals of the tests in `servo/chrome_names.rs` and `servo/chrome_after.rs`) | Embedder control: `ParseOptions`, a non-exhaustive set of options whose default is upstream's behaviour, is carried by `ParserContext` and by `SelectorParser` (from the context wherever one exists), and set through new `_with_options` forms of `StylesheetContents::from_str`, `Stylesheet::from_str` and `parse_style_attribute`. Its first field, `attribute_s_flag` (default `true`, Selectors 4 section 6.3), is what servo's `SelectorParser` answers to `selectors-attr-flag-hook`'s hook, so an embedder decides per sheet whether the `s` attribute flag parses; upstream always accepts it and has no per-parse options | `viper-style::cascade fork_patches::stylesheet_parse_options_decide_the_s_flag` | Candidate; draft to the owner first | Viper STY-FORK-1 | 167 / 97 |
| `value-grammar-options` | `stylo`: `stylesheets/parse_options.rs`, `stylesheets/supports_rule.rs`, `stylesheets/mod.rs`, `properties/mod.rs`, `values/specified/text.rs`, `properties/longhands.toml`, `properties/shorthands.toml`, `properties/shorthands.rs`; the test import of `values/specified/box.rs` | Embedder control and standard grammars: `ParseOptions` gains `value_aliases` (`(property, spelling, keyword)`: every whole identifier of a declared value equal to a listed spelling is replaced by its keyword before the grammar parses) and `refused_values` (`(property, keyword or function)`: a declared value holding a listed identifier or function name at any depth is invalid; an unquoted `url(…)` token names the function `url`), both ASCII case-insensitive, in every origin, empty by default, applied in `PropertyDeclaration::parse_into` (style rules, `style` attributes, `@supports` and `CSS.supports`), and `unsupported_values` (the same shape), which only a supports condition reads (`@supports` and `CSS.supports`). Servo builds also parse the standard grammars upstream builds for Gecko or behind `layout.unimplemented`: `text-decoration-line`'s `spelling-error` and `grammar-error` (CSS Text Decoration 4 section 2.1), `text-indent`'s `hanging` and `each-line` (CSS Text 3 and 4 section 9.1), `text-wrap-style` with `pretty` and the `text-wrap` shorthand (CSS Text 4 sections 5.4 and 5.5), and `counter-reset`, `counter-increment` and `counter-set` (CSS Lists 3 section 4) | `viper-style::api value_grammar::value_grammar_options_take_a_test_list` (and `value_grammar_basic_answers`, Viper's Basic lists) | Options: candidate, draft to the owner first; grammars: candidate | Viper STY-FORK-2; unquoted `url(…)`: Viper STY-FORK-URL-1 | 197 / 182 |
| `servo-scripting-media-feature` | `stylo`: `servo/media_features.rs`; `stylo_atoms`: `static_atoms.txt` | Standard: Media Queries 5 section 9.1's `scripting` feature (`none`, `initial-only` or `enabled`), which upstream's servo list lacks; it evaluates to `enabled`, because the embedder runs scripts | `viper-style::api value_grammar::servo_scripting_media_feature_is_enabled` | Candidate; draft to the owner first | Viper STY-FORK-2 (from `chrome-value-parsing`, V10b-6) | 22 / 44 |
| `to-arc-provenance` | `stylo`: `stylesheets/container_rule.rs`, `values/computed/mod.rs`, `properties/properties.mako.rs` | Soundness: the container lookup rebuilt an `Arc` from `&ComputedValues` with `ComputedValues::to_arc` (`Arc::from_raw_addrefed`), a reference that grants no access to the reference count, undefined behaviour under both of Miri's aliasing models; the lookup now keeps the style it has (the caller's reference, or a clone of the element data's `Arc`), and servo builds drop `to_arc` | `viper-style::api containers::a_container_query_matches_under_miri` (the gate, named; Miri under both models in the PR's pool Miri job and the nightly slow run) | Candidate; draft to the owner first | Viper V10b-10a | 58 / 0 |
| `servo-container-queries` | `stylo`: `stylesheets/rule_parser.rs`, `values/specified/length.rs`, `stylesheets/container_rule.rs` (its tests), `properties/computed_value_flags.rs`, `properties/shorthands.toml`, `properties/shorthands.rs`; `stylo_static_prefs`: `preferences.toml`, `src/lib.rs` (its test) | Standard: servo builds parse CSS Conditional 5's `@container` rules (section 5.4), container relative lengths (section 7), `style()` queries (section 6.2) and the `container` shorthand (section 5.3), which upstream leaves out of servo builds (behind its other build feature) or turns off, and a new computed-value flag `DEPENDS_ON_CONTAINER_QUERY` marks every style whose matching evaluated a container condition | `viper-style::api containers::servo_container_queries_evaluate` | Candidate; draft to the owner first | Viper V10b-10a | 40 / 106 |
| `container-size-px` | `stylo`: `dom.rs`, `stylesheets/container_rule.rs`, `values/specified/length.rs`, `queries/values.rs`, `gecko/wrapper.rs` | Precision: `TElement::query_container_size` answers in CSS px instead of app units (1/60 px), so an embedder's sizes in finer units (1/64 px) compare and compute exactly in size queries and container relative lengths | `viper-style::api containers::container_size_px_compares_exactly` | Candidate; draft to the owner first | Viper V10b-10a | 52 / 27 |
| `line-height-number-f64` | `stylo`: `values/specified/font.rs`, `values/computed/font.rs`, `device/servo.rs`, `properties/longhands.toml`, `properties/shorthands.rs` | Precision: a unitless `line-height` keeps its number as written: in servo builds the computed number is `f64`, read from the number token's text or from a math function of numbers evaluated in `f64`, so the used line height (CSS Inline 3 section 5.1) is the exact number times the font size (`calc(20 / 12)` of 12px is 20px, where the `f32` number makes it a little less); the specified number keeps the parsed one for serialization, and the declaration is boxed for the extra `f64` | `viper-style::cascade fork_patches::line_height_number_f64` | Candidate; draft to the owner first | Viper V10b-8b | 252 / 51 |
| `selector-names-hook` | `stylo`: `stylesheets/parse_options.rs`, `stylesheets/mod.rs`, `servo/selector_parser.rs`, `matching.rs`, `properties/properties.mako.rs` | Embedder control: `ParseOptions` gains `selector_names`, an embedder's `SelectorNames` (default `None`), which servo's `SelectorParser` asks before its own names: the pseudo-classes and pseudo-elements beyond servo's (Selectors 4 section 3.9 makes any other name invalid), the names servo parses that sheets other than user-agent sheets refuse, what may follow a pseudo-element in its compound (Selectors 4 section 3.6.3 and each pseudo-element's own specification), and the aliases of `:is()` over compound selectors; its name methods receive the enclosing `SelectorParser`, so the selectors an embedder parses in a functional name's arguments keep the sheet's declared namespaces, origin, supports-condition mode and options as the enclosing selector does; without a hook, or where the hook does not answer, the parser gives upstream's names and rule (since Viper STY-FORK-3b, which retired this branch's default name tables). `PseudoElement::Unmatched` holds its name in ASCII lowercase (with `()` when functional) instead of a kind, so `PseudoElement` is `Clone` and no longer `Copy` (`index()` and `from_eager_index` match the variants instead of `as usize` and a transmute), and servo's `ComputedValues` grows from 232 to 248 bytes; upstream has no such hook | `viper-style::api fork_patches::selector_names_hook_in_stylesheets_and_queries` | Candidate; draft to the owner first | Viper STY-FORK-3a; extended by Viper STY-FORK-3a2 and STY-FORK-3b | about 320 / 380 |
| `percentage-number-f64` | `stylo`: `values/specified/percentage.rs`, `values/specified/length.rs`, `values/computed/length_percentage.rs` | Precision: a `<length-percentage>` written as a percentage keeps the number written: in servo builds the specified `NoCalcPercentage` and the computed `LengthPercentage` keep the fraction in `f64` (the percentage token's text over 100, when that rounds to the token's `f32` fraction), so a layout can resolve the percentage from the number written for any number of significant digits (CSS Values 4 section 5.1.3; `66.666667%` is not the `f32` fraction's `66.66667`); every value servo computes and serializes still comes from the `f32` fraction, and the computed `LengthPercentage` is 16 bytes instead of 8 | `viper-style::cascade fork_patches::percentage_number_f64` | Candidate; draft to the owner first | Viper V10b-8c | 142 / 52 |
| `servo-device-media-features` | `stylo`: `servo/media_features.rs`, `device/servo.rs`; `stylo_atoms`: `static_atoms.txt` | Standard: Media Queries 5's `color-gamut` (section 6.4), `dynamic-range` (6.5), `prefers-reduced-motion` (12.1), `prefers-contrast` (12.3) and `forced-colors` (12.4), which upstream's servo list lacks, so a query on one was unknown; each reads the embedder's setting from the `Device` (`DeviceMediaFeatures`, defaulting to `srgb`, `standard`, `no-preference`, `no-preference`, `none`), and `Device::forced_colors` returns its setting instead of a fixed `none` | `viper-style::cascade device::servo_device_media_features_take_the_config` | Candidate; draft to the owner first | Viper STY-FORK-DEVICE-1 | 190 / 118 |
| `vertical-align-longhand` | `stylo`: `stylesheets/parse_options.rs`, `properties/mod.rs`, `properties/shorthands.rs`, `properties/longhands.toml` | Embedder control: `ParseOptions` gains `vertical_align_longhand` (default `false`, upstream's CSS Inline 3 shorthand). When set, `vertical-align` takes CSS 2.1 section 10.8.1's grammar (one value) and still declares the box's three parts, which then hold its value alone, while declarations of `alignment-baseline`, `baseline-shift` and `baseline-source` go to the internal longhands `-x-alignment-baseline` (SVG 1.1 section 10.9.2's initial `auto`), `-x-baseline-shift` and `-x-baseline-source`, so they cascade on their own; the box's `baseline_source` is then always `auto`, and a layout reads `-x-baseline-source` where it is | `viper-style::cascade resolved::vertical_align_longhand_parts_cascade_apart` | Candidate; draft to the owner first | Viper STY-FORK-VA-1 | 121 / 91 |
| `engine-gates` | `stylo`: `properties/longhands.toml`, `properties/shorthands.toml`, `properties/shorthands.rs`, `values/specified/font.rs`, `values/specified/text.rs`, `properties/declaration_block.rs` (tests) | Standard: 46 longhands and 13 shorthands of CSS Scroll Snap 1, CSS Fragmentation 3, CSS Multi-column 1, CSS Box Sizing 4, CSS Motion Path 1, CSS Scroll Anchoring 1, CSS Anchor Positioning 1, CSS UI 4, CSS Overflow 3 and 4 and CSS Shapes 1 are built only for upstream's other engine, so servo builds dropped their declarations; their engine gates go, and they parse and compute in servo builds. Likewise, second group: 48 longhands of CSS UI 4, CSS Fonts 4, CSS Text 3 and 4, CSS Text Decoration 3 and 4, CSS Inline 3, CSS Ruby 1, CSS Writing Modes 3, CSS Images 3, CSS Color Adjustment 1, Scroll-driven Animations 1, Filter Effects 1, CSS Masking 1, SVG 2, MathML Core and the Compatibility Standard, with the serde derives two of their value types lacked. Third group: `word-break`'s `break-word` keyword, which CSS Text 3 section 5.2 keeps for compatibility | `viper-style::cascade fork_patches::engine_gates` | Candidate; draft to the owner first | Viper V10b-7f; second group: Viper STYLO-PIN-A; third: Viper STYLO-PIN-B | 133 / 183 |
| `normal-color-scheme-option` | `stylo`: `device/servo.rs` | Embedder control: CSS Color Adjustment 1 section 2.1 renders an element whose `color-scheme` is `normal` (it lists no scheme) in the user agent's default scheme, and upstream's servo `Device` always uses the user's preferred one for its system colours and `light-dark()`; the `Device` gains `NormalColorScheme` (`Preferred`, upstream's answer and the default, `Light` or `Dark`), read only for `normal`, so a listed scheme (`light`, `dark`, `light dark`) still follows the author and the preference | `viper-style::cascade device::normal_color_scheme_takes_the_config` | Candidate; draft to the owner first | Viper STY-FORK-SCHEME-1 | 53 / 82 |
| `animation-names-continue` | `stylo`: `servo/animation.rs` | Standard: CSS Animations 1 section 3 runs one animation for each name of `animation-name`, and upstream's servo `maybe_start_animations` returned from its loop over the names after updating the first name that matches a running animation, so every later name was neither started (a name added after a running one) nor updated (a later name's changed `animation-*` values, such as a pause); the loop now goes on with the next name | `viper-style::animation css_animation_cases` (cases `name-added`, `later-name-paused`) | Candidate; draft to the owner first | Viper STY-FORK-ANIM-1 | 7 / 0 |
| `pseudo-animation-rule` | `stylo`: `dom.rs`, `style_resolver.rs`, `matching.rs` | Standard: CSS Transitions 1 section 3 compares a style change against the after-change style, which includes the running animations, and upstream matched a `::before` or `::after` with no animation declarations, so a base value changed under the pseudo-element's running animation started a transition; `TElement` gains `pseudo_animation_rule` (default none, upstream's answer), which matching the pseudo-element adds at the animations level, and servo's `process_animations_for_pseudo` no longer returns early on an empty set, so that level leaves the rule node when the pseudo-element's last animation is cancelled | `viper-style::animation css_animation_cases` (cases `pseudo-transition-under-animation`, `pseudo-animation-removed`) | Candidate; draft to the owner first | Viper STY-FORK-ANIM-1 | 27 / 0 |
| `animation-name-entries` | `stylo`: `servo/animation.rs` | Standard: CSS Animations 1 section 2 runs one animation for each entry of `animation-name`, a name listed twice running twice, and matches a changed list against the running animations from its last entry to its first, each entry taking the last running animation of its name; upstream's servo `maybe_start_animations` matched a running animation by its name alone, so a repeated name ran one animation with the later entry's values, and `is_cancelled_in_new_style` read the name's first entry. An `Animation` now records its entry among the entries of its name, counted from the last (`name_index`), and both spots match on it | `viper-style::animation css_animation_cases` (cases `name-repeated`, `name-repeated-added`) | Candidate; draft to the owner first | Viper STY-FORK-ANIM-2 | 44 / 0 |
| `minimum-logical-font-size` | `stylo`: `values/specified/font.rs`, `device/servo.rs` | Embedder control: CSS Fonts 4 leaves a minimum font size to the user agent, and a minimum that applies only to sizes following the default font size needs to know which those are; upstream keeps that only for sizes derived from a keyword through `em`, percentages, `smaller` and `larger`. In servo builds each computed font size carries `follows_default` (a size keyword; `smaller`, `larger`, a percentage or a font-relative length other than `rem` of a parent size that follows it), and the `Device` gains a minimum logical font size (default none, upstream's answer) that clamps the used size of those sizes only, the computed size staying as computed | `viper-style::cascade stylo_pin_b::minimum_logical_font_size_flags_and_no_minimum` | Candidate; draft to the owner first | Viper STYLO-PIN-B | 80 / 117 |
| `servo-content-language` | `stylo`: `device/servo.rs` (its test) | Standard, no code: HTML sections 3.2.6.2 and 15.3 give an element the language of its nearest inclusive ancestor with `lang`, which font selection and metrics read. Servo builds already compute the content language (`-x-lang`, a prioritary, inherited font longhand) from a presentational hint an embedder gives, and the font metrics provider receives it with the font; no stylesheet can set it, and with no hint it is empty. The fork test pins that behaviour, so that a rebase that loses it fails | `viper-style::cascade stylo_pin_b::servo_content_language_is_empty_without_a_hint` | Nothing to offer (upstream's behaviour) | Viper STYLO-PIN-B | 0 / 125 |
| `text-autospace-initial` | `stylo`: `properties/longhands.toml`, `properties/declaration_block.rs` (its test) | Standard: CSS Text 4 gives `text-autospace` the initial value `normal`, and upstream had `no-autospace` | `viper-style::cascade stylo_pin_b::text_autospace_initial_is_normal` | Candidate; draft to the owner first | Viper STYLO-PIN-B | 5 / 13 |
| `selectors-host-context` | `selectors`: `parser.rs`, `matching.rs`, `builder.rs`; `stylo`: `servo/selector_parser.rs`, `stylesheets/parse_options.rs` (its tests); `stylo_malloc_size_of`: `lib.rs` | Standard: CSS Scoping 1 section 3.2.3's `:host-context(<compound-selector>)`, which upstream's `selectors` has no component for. A `Parser` hook, `parse_host_context` (default `false`), parses it as a new component, `Component::HostContext`, where `:host()` parses; in the context of a shadow tree it matches the featureless host when its compound selector matches the host or one of the host's shadow-including ancestors, and elsewhere nothing. Its specificity is a pseudo-class's plus its argument's, and `compound_matches_featureless_host` lets it match the featureless host, so Stylo files its rules with a shadow root's host rules. Servo's `SelectorParser` enables it | `viper-style::shadow_host_context host_context_matches_by_the_host_or_an_ancestor` | Candidate; draft to the owner first | Viper S3-13e3 | 112 / 87 |
| `servo-standard-pseudo-elements` | `stylo`: `servo/selector_parser.rs` | Embedder control and standard pseudo-elements: CSS Pseudo-Elements 4's `::target-text`, `::spelling-error`, `::grammar-error` and `::search-text`, the CSS Custom Highlight API's `::highlight()`, CSS Overflow 5's `::scroll-marker`, `::scroll-marker-group`, `::scroll-button()` and `::column`, CSS View Transitions 1's `::view-transition`, and HTML's `::picker()`, `::picker-icon` and `::checkmark` had no variant in servo builds, so an embedder's `SelectorNames` could build them only as `Unmatched`, all in one rule bucket. Each gains its own `PseudoElement` variant and index, so its rules are in a bucket of their own; they cascade lazily, accept the user-action pseudo-classes (Selectors 4 section 3.6.3), and the functional ones hold their argument (`has_argument`, so their bucket's rules are matched against it). Servo's own parser does not build them: without a hook it refuses the names, as upstream does | `viper-style::cascade stylo_pin_b::servo_standard_pseudo_elements_have_their_own_variants` | Candidate; draft to the owner first | Viper STYLO-PIN-B | 126 / 104 |
| `system-color-palette` | `stylo`: `device/system_colors.rs` (new), `device/mod.rs`, `device/servo.rs` | Embedder control: CSS Color 4 section 6.2 leaves the values of the system colours to the user agent and its platform, and upstream's servo `Device::system_color` fixes one light and one dark table, so an embedder cannot give a device's own colours; the `Device` gains `SystemColorPalette` (`set_system_colors`, `system_colors`), a light and a dark `SystemColors` table of the nineteen colours, read through the element's used scheme, the deprecated colours mapped as section 6.2.1 says, upstream's values the default | `viper-style::cascade system_colors::system_color_palette_reaches_the_cascade` | Candidate; draft to the owner first | Viper STY-SYSTEM-COLORS-1 | 209 / 153 |
| `servo-scrollbars-margin-trim` | `stylo`: `properties/longhands.toml`, `properties/declaration_block.rs` (its tests) | Standard: CSS Scrollbars Styling 1's `scrollbar-color` and `scrollbar-width` sat behind upstream's `layout.unimplemented` preference, which servo builds never set, and CSS Box 4's `margin-trim` was built for upstream's other build only, so servo builds dropped their declarations; their gates go, and they parse and compute in servo builds (painting and laying them out stay the embedder's) | `viper-style::cascade stylo_pin_c::servo_scrollbars_margin_trim_compute` | Candidate; draft to the owner first | Viper STYLO-PIN-C | 8 / 59 |
| `servo-paged-media` | `stylo`: `stylesheets/rule_parser.rs`, `properties/longhands.toml`, `stylist.rs`, `values/specified/box.rs`, `properties/properties.mako.rs` (the size test), `stylesheets/page_rule.rs` (its tests) | Standard: CSS Paged Media 3's `@page` rule (section 3) and its `size` descriptor (section 7.1) parsed in upstream's other build only, so servo builds dropped them; they parse in servo builds, with the page selectors and the margin descriptors, and `Stylist::compute_for_page` cascades the matching `@page` rules of every origin over the root's style; `BreakBetween` gains CSS Fragmentation 3 section 3.1's `avoid-page`, `recto`, `verso`, `avoid-column` and `column`, which upstream had in neither build. Margin at-rules stay the other build's | `viper-style::cascade stylo_pin_c::servo_paged_media_parses_page_rules_and_break_values` | Candidate; draft to the owner first | Viper STYLO-PIN-C | 91 / 101 |
| `pseudo-element-hooks` | `stylo`: `device/pseudo_element_hooks.rs` (new), `device/mod.rs`, `device/servo.rs`, `properties/cascade.rs`, `properties/properties.mako.rs`, `rule_cache.rs`, `style_adjuster.rs` | Embedder control: CSS Pseudo-Elements 4 and CSS Lists 3 name the properties that apply to `::placeholder`, `::first-letter`, `::first-line` and `::marker` and leave the user agent's own pseudo-element styles to it; upstream fixes each restriction in the engine and adjusts no pseudo-element after the cascade in servo builds. The servo `Device` gains `PseudoElementHooks`: per pseudo-element, the longhands that apply in author and user rules (or all), in place of the engine's set, and a `PseudoElementAdjuster` run after the engine's adjustments with the originating element's name; the defaults are the engine's sets and no adjustment | `viper-style::cascade stylo_pin_c::pseudo_element_hooks_keep_the_engines_sets` | Candidate; draft to the owner first | Viper STYLO-PIN-C | 200 / 65 |
| `servo-remaining-media-features` | `stylo`: `servo/remaining_media_features.rs` (new), `servo/mod.rs`, `servo/media_features.rs`, `device/servo.rs`, `stylesheets/parse_options.rs`, `queries/feature_expression.rs`; `stylo_atoms`: `static_atoms.txt` | Standard: the twenty media features of Media Queries 4 and 5 that upstream's servo list lacks (`color`, `color-index`, `monochrome`, `grid`, `update`, `overflow-block`, `overflow-inline`, `device-aspect-ratio`, `horizontal-viewport-segments`, `vertical-viewport-segments`, `display-mode`, `environment-blending`, `inverted-colors`, `nav-controls`, `video-color-gamut`, `video-dynamic-range`, `prefers-reduced-transparency`, `prefers-reduced-data`, `prefers-bold-text`, `ua-color-scheme`), so a query on one was unknown. Each evaluates from `RemainingMediaFeatures`, the embedder's settings the servo `Device` keeps (`device-aspect-ratio` from the device's size, `ua-color-scheme` from the device's scheme unless set), and `ParseOptions::unknown_media_features` names the media features the parser leaves unknown; its default is these twenty, so the default options parse as upstream does | `viper-style::cascade stylo_pin_d::servo_remaining_media_features_stay_unknown_under_basic` | Candidate; draft to the owner first | Viper STYLO-PIN-D | 552 / 155 |
| `registered-pseudo-elements` | `stylo`: `servo/selector_parser.rs`, `selector_parser.rs`, `device/pseudo_element_hooks.rs` | Embedder control: CSS Pseudo-Elements 4 lets a user agent style pseudo-elements of its own, and upstream's servo build has a fixed set: an embedder's `SelectorNames` could only build `Unmatched`, whose names share one rule bucket and one restriction. `PseudoElement::Registered` holds a name the embedder registers (`PseudoElement::registered`), with its own rule bucket (`PerPseudoElementMap` keys it by name), its own restriction in `PseudoElementHooks`, a lazy cascade, the user-action pseudo-classes after it and its own serialization | `viper-style cascade::document::stylo_pin_d_tests::registered_pseudo_elements_cascade_from_their_own_rules` | Candidate; draft to the owner first | Viper STYLO-PIN-D | 119 / 151 |
| `servo-math-display` | `stylo`: `values/specified/box.rs`, `style_adjuster.rs` | Standard: MathML Core section 2.1's `math` `<display-inside>` was in neither build, so `display: math` was dropped; servo builds parse `math`, `inline math` and `block math` (`math` alone is inline), serialize the shortest form, blockify to `block math`, and compute `block flow` and `inline flow` on an element that is not a MathML element, a pseudo-element included | `viper-style::cascade stylo_pin_e::servo_math_display_computes` | Candidate; draft to the owner first | Viper STYLO-PIN-E | 49 / 38 |
| `servo-math-fonts` | `stylo`: `properties/longhands.toml`, `properties/cascade.rs`, `values/specified/font.rs`, `values/computed/font.rs`, `properties/declaration_block.rs` (its tests) | Standard: MathML Core's `math-depth` and `math-style` sat behind upstream's `layout.unimplemented`, and `font-size: math` and the `math` generic family were built for upstream's other build only, so servo builds dropped them; they parse and compute, and `font-size: math` scales the parent's size by MathML Core section 3.3's factor for the change of `math-depth` (the inherited font's MATH table scales when the embedder's metrics give them, else 0.71 per level), the used size clamped by `minimum-logical-font-size` | `viper-style::cascade stylo_pin_e::servo_math_fonts_compute` | Candidate; draft to the owner first | Viper STYLO-PIN-E | 127 / 65 |
| `servo-preserve-spaces` | `stylo`: `properties/longhands.toml`, `properties/declaration_block.rs` (its test) | Standard: CSS Text 4 section 4.1's `white-space-collapse: preserve-spaces` was an extra value of upstream's other build, so servo builds dropped it; it parses and computes (its `-moz-pre-space` alias stays the other build's) | `viper-style::cascade stylo_pin_e::servo_preserve_spaces_computes` | Candidate; draft to the owner first | Viper STYLO-PIN-E | 7 / 16 |
| `servo-filter-url` | `stylo`: `values/specified/effects.rs`, `values/computed/effects.rs`, `values/animated/effects.rs`, `url/servo.rs`, `properties/declaration_block.rs` (its test) | Standard: Filter Effects 1 section 5's `<url>` filter was typed `Impossible` in servo builds, so a `filter` or `backdrop-filter` holding `url()` was dropped at parse time; it parses and computes with servo's specified and computed URL types, as upstream's other build has it with its own, and computes without a context (`CssUrl::to_computed_url`) | `viper-style::cascade stylo_pin_e::servo_filter_url_computes` | Candidate; draft to the owner first | Viper STYLO-PIN-E | 30 / 45 |
| `text-spacing-trim-longhand` | `stylo`: `values/specified/spacing_trim.rs` (new), `values/specified/mod.rs`, `values/computed/mod.rs`, `properties/longhands.toml`, `properties/data.py`, `properties/declaration_block.rs` (its test) | Standard: CSS Text 4 section 8.5's `text-spacing-trim` is not in upstream; servo builds get the longhand (inherited, initial `normal`) with the Editor's Draft's grammar, `auto`, `trim-all`, `normal`, `space-all`, `trim-both` and any combination of one keyword per position, computed as three keywords | `viper-style::cascade stylo_pin_e::text_spacing_trim_computes_and_inherits` | Candidate; draft to the owner first | Viper STYLO-PIN-E | 278 / 107 |
| `unknown-properties` | `stylo`: `stylesheets/parse_options.rs`, `properties/properties.mako.rs` | Embedder control: an embedder had no way to leave a property the build parses unknown in one document, as `unknown_media_features` does for media features; `ParseOptions::unknown_properties` names them (default none), and a declaration or supports condition naming one, by its declared name, is dropped or false | `viper-style::cascade stylo_pin_e::unknown_properties_under_basic` | Candidate; draft to the owner first | Viper STYLO-PIN-E | 30 / 31 |
| `math-font-size-specified` | `stylo`: `properties/cascade.rs` | Standard: MathML Core section 4.5 scales the inherited `font-size` by the change of `math-depth` only for a specified `font-size: math`, but the cascade rescaled any computed size carrying the `math` keyword, which `font-size: inherit` copies from the parent, so MathML Core Appendix A's accent (`font-size: inherit` under `math-depth: add(1)`) shrank; the cascade now rescales only when the declaration it applied for the element, after substitution, is `font-size: math` | `viper-style::cascade stylo_pin_f::math_font_size_specified_keeps_the_accent_size` | Candidate; draft to the owner first | Viper STYLO-PIN-F | 29 / 42 |
| `servo-fragment-urls` | `stylo`: `url/servo.rs`, `properties/declaration_block.rs` (its test, and `servo-filter-url`'s) | Standard: CSS Values 4 section 4.5.1's fragment-only `url()` names an element of the current document whatever the sheet's base and serializes as just the fragment, but servo builds kept only the URL resolved against the base and could not tell a fragment (`CssUrl::is_fragment` logged an error and answered false); `is_fragment` answers from the original text, which starts with `#`, and such a URL computes to the new `ComputedUrl::Fragment`, its text as written, so it serializes as specified and two with the same text are equal; other URLs compute and serialize as before | `viper-style::cascade stylo_pin_f::servo_fragment_urls_compute_as_written` | Candidate; draft to the owner first | Viper STYLO-PIN-F | 24 / 75 |
| `deprecated-system-colors` | `stylo`: `device/system_colors.rs` | Standard: CSS Color 4's deprecated system colours (section 6.2.1, now its Appendix A) compute to the colour that section names, and it maps `ThreeDHighlight` and `ThreeDLightShadow` to `ButtonBorder`, as it does the other 3-D border colours, while upstream's match, which `system-color-palette` moved unchanged into `SystemColors::get`, gave them `ButtonFace`; `get` now answers them with `ButtonBorder`, and every other deprecated colour keeps its mapping, which the section's table confirms | `viper-style::cascade system_colors::deprecated_system_colors_follow_css_color_4` | Candidate; draft to the owner first | Viper STYLO-PIN-G | 10 / 50 |
| `animation-underlying-value` | `stylo`: `servo/animation.rs`, `matching.rs` | Standard: CSS Animations 1 section 3 builds a missing 0% or 100% keyframe from the property's computed value, and Web Animations 1 composites a keyframe effect over its underlying value (the result of the effects under it, else the value without animations), while upstream baked those keyframes from the element's new style, which the animations level already animated, so each regeneration of the keyframes (a rule change, an `animation-*` change) took the animation's own value: a `to`-only fade halved again at each full restyle. The keyframes' base is now the style cascaded without the animations and transitions levels, and an implicit keyframe is an underlying value filled in when the animation is sampled: an earlier animation's result on the property, else the element's value without animations, refreshed on each restyle | `viper-style::animation underlying::an_implicit_from_keyframe_is_stable_across_full_restyles` (and the three other `underlying` tests) | Candidate; draft to the owner first | Viper STY-ANIM-IMPLICIT-1 | 209 / 114 |
| `selectors-element-backed-after` | `selectors`: `parser.rs`; `stylo`: `servo/selector_parser.rs`, `stylesheets/parse_options.rs` (its docs and test) | Standard and embedder control: CSS Pseudo-Elements 4 section 5 allows every pseudo-class after an element-backed pseudo-element, as after `::part()` (CSS Shadow Parts 1), but upstream never asked the parser after one and refused every pseudo-class after one that accepts no state pseudo-classes, so `::details-content:hover` or `:open` was a syntax error that no embedder could allow. The parser now sets `CHECK_AFTER_PSEUDO_ELEMENT` for element-backed pseudo-elements too, so `Parser::valid_after_pseudo_element` (and servo's `SelectorNames::valid_after`) decides; without an answer, CSS's rule: any pseudo-class that is not tree-structural (`valid_after_element_backed`) | `viper-style::cascade stylo_pin_h::element_backed_pseudo_elements_ask_the_hook` | Candidate; draft to the owner first | Viper STYLO-PIN-H | 92 / 103 |
| `orphans-widows-longhands` | `stylo`: `properties/longhands.toml`, `properties/counted_unknown_properties.py`, `values/generics/mod.rs`, `properties/declaration_block.rs` (its test) | Standard: CSS Fragmentation 3's `orphans` and `widows` (section 4.4: inherited, `<integer [1,∞]>`, initial 2) were in neither upstream build, so their declarations were dropped and a paginating layout could not read them; servo builds parse and compute them, and they leave the list of counted unknown properties | `viper-style::cascade stylo_pin_h::orphans_and_widows_compute_and_inherit` | Candidate; draft to the owner first | Viper STYLO-PIN-H | 30 / 25 |
| `servo-standard-keywords` | `stylo`: `properties/longhands.toml`, `logical_geometry.rs`, `properties/declaration_block.rs` (its test) | Standard: `background-attachment: local` (CSS Backgrounds 3 section 2.5), `font-variant-caps`' `all-small-caps`, `petite-caps`, `all-petite-caps`, `unicase` and `titling-caps` (CSS Fonts 4 section 6.6) and `writing-mode`'s `sideways-rl` and `sideways-lr` (CSS Writing Modes 4 section 3.1) were values of upstream's other build only, so servo builds dropped a declaration holding one; they parse and compute in every build, the sideways values with the writing-mode flags that build gave them | `viper-style::cascade stylo_pin_h::servo_standard_keywords_compute` | Candidate; draft to the owner first | Viper STYLO-PIN-H | 20 / 25 |
| `servo-justify-items-legacy` | `stylo`: `style_adjuster.rs`, `matching.rs`, `properties/declaration_block.rs` (its test) | Standard: CSS Box Alignment 3 section 7.1 computes a bare `legacy` `justify-items` to the inherited value when that value includes `legacy`, but upstream compiled that adjustment, and the restyle of children when an element's `legacy` value changes, for its other build only, so servo builds computed it to `normal`; both run in servo builds, which set the computed value whole, the specified `legacy` kept | `viper-style::cascade stylo_pin_h::servo_justify_items_legacy_takes_the_inherited_value` | Candidate; draft to the owner first | Viper STYLO-PIN-H | 22 / 19 |
| `script-animations` | `stylo`: `servo/animation.rs`, `matching.rs` | Embedder control: Web Animations 1's `Element.animate()` and `KeyframeEffect` make animations no `animation-name` entry owns, and `cancel()` removes a CSS animation's effect without its entry starting it again (CSS Animations 2 section 4.2: a cancelled CSS animation stays cancelled until its entry leaves the list), but upstream's servo model holds only the animations its style starts, a `KeyframesAnimation` can be resolved only inside the traversal (it needs the element's resolver), and a cancelled animation is started again at the next restyle. An `Animation` now has a script origin (`script`) and a script-cancelled mark (`script_cancelled`); `ElementAnimationSet::script_keyframes` queues `ScriptKeyframes`, which `process_animations_for_style` turns into animations started now or into new steps of the live animation of their id; no entry starts, updates or cancels a script animation, and a script-cancelled one gives no value and its entry does not restart it | `viper-style animation::api::tests::fork::script_keyframes_run_from_the_next_restyle` (and `a_css_animation_script_cancelled_gives_no_value_and_is_not_restarted`) | Candidate; draft to the owner first | Viper WAAPI-FORK-1 | 162 / 73 |
| `animation-zero-duration` | `stylo`: `servo/animation.rs` | Standard: CSS Animations 1 and Web Animations 1 section 4.6 run a 0s animation with an active duration of 0, in its after phase from its start, so it dispatches `animationstart` and `animationend` and fills as `animation-fill-mode` says, but upstream's servo `maybe_start_animations` started none and `is_cancelled_in_new_style` cancelled a running one whose duration became 0. Both now keep it, and its progress (`progress_at`) is negative infinity before its start and positive infinity from it on, never undefined; `iterate_by` stops at the last iteration for an infinite progress, and `has_ended` judges a pending animation by its time, as a running one, and ends a 0s animation at its start whatever iterations remain; `iterate_if_necessary` moves a running 0s animation to its last iteration at its start, and a paused 0s animation's value is its time since its start (`paused_at`, `paused_progress`), so a resume keeps the rest of its delay | `viper-style::animation css_animation_cases` (the nine `zero-duration` cases) | Candidate; draft to the owner first | Viper WAAPI-FORK-1 | 103 / 101 |
| `property-animation-timing-function` | `stylo`: `servo/animation.rs` | Embedder control: CSS Transitions 2 section 6.1 gives a transition's effect the transition's timing function as its easing, which `getTiming()` reports, but `PropertyAnimation`'s timing function was private; `PropertyAnimation::timing_function` returns it | `viper-style animation::api::tests::fork::a_transition_gives_its_timing_function` | Candidate; draft to the owner first | Viper WAAPI-FORK-1 | 6 / 17 |
| `servo-appearance` | `stylo`: `properties/longhands.toml`, `properties/declaration_block.rs` (its tests) | Standard: CSS UI 4's `appearance` (section 5.2) and its legacy prefixed alias (section 5.2.1) sat behind upstream's `layout.unimplemented` preference, which servo builds never set, so an author's `appearance: none` was dropped and no embedder could lay out a form control without its widget; the gate goes, and they parse and compute in servo builds with upstream's values (`base` and `base-select` behind their own preferences, the internal values in privileged sheets alone); laying out and painting a widget by it stay the embedder's | `viper-style::cascade style_appearance::appearance_computes_from_the_ua_sheet_and_authors` | Candidate; draft to the owner first | Viper STYLE-APPEARANCE-1 | 8 / 58 |
| `servo-device-posture` | `stylo`: `servo/remaining_media_features.rs`, `servo/media_features.rs`; `stylo_atoms`: `static_atoms.txt` | Standard: the Device Posture API's `device-posture` media feature (section 5), which upstream's servo list lacks, so a query on it was unknown; it evaluates from `RemainingMediaFeatures::device_posture` (default `continuous`), matches in a boolean context for both postures, and joins the features the default parse options leave unknown, so they parse as upstream does | `viper-style::cascade stylo_pin_j::servo_device_posture_takes_the_config` | Candidate; draft to the owner first | Viper STYLO-PIN-J | 39 / 34 |
| `content-alt-counters` | `stylo`: `values/specified/counters.rs` | Standard: CSS Generated Content 3 section 1.1 lets `<counter>` (`counter()` and `counters()`, with their styles) follow the `/` of `content`'s alternative text, which an accessible name reads; upstream refused them past the `/`, so a declaration such as `content: "" / counter(n)` was invalid and its pseudo-element had no box. They now parse there; images and quotes stay refused after the `/`, as the grammar has them | `viper-style::cascade content_alt_counters::content_alt_counters_resolve_in_the_alternative_text` | Candidate; draft to the owner first | Viper A11Y-ALT-COUNTER-1 | 8 / 64 |
| `servo-reset-only-difference` | `stylo`: `servo/restyle_damage.rs`, `properties/properties.mako.rs` | Performance: the servo build's style difference never set `reset_only` (upstream's "FIXME(emilio): Differentiate between reset and inherited properties"), so every change of an element recascaded all its children, and a `display: none` child lost its subtree's data. A change is reset only now when what a child inherits is equal: every inherited struct, the writing mode, the effective zoom, the inherited flags and the visited style (`ComputedValues::inherits_equal`); inherited custom properties are compared as before, and a child that inherits a reset property explicitly still recascades | `viper-style::cascade reset_only::a_reset_only_change_recascades_no_child` | Candidate; draft to the owner first | Viper STYLO-RESET-ONLY-1 | 37 / 0 |
| `named-container-requery` | `stylo`: `stylesheets/container_rule.rs` | Correctness: a container condition that names its container (`@container card`, with or without a query) is marked as a style query's too, so the restyle a `container-name` change sends (`RESTYLE_IF_AFFECTED_BY_NAMED_STYLE_CONTAINER`, which re-matches only those) reaches it on every descendant; upstream marked only `style()` conditions, so a renamed container's grandchildren kept their old match | `viper-style::cascade container_names::a_renamed_container_re_matches_its_grandchildren` | Candidate; draft to the owner first | Viper STYLO-RESET-ONLY-1 (for STYLO-CONTAINER-NAME-RESTYLE-1) | 10 / 0 |
| `position-visibility-anchor-keywords` | `stylo`: `values/specified/position.rs`, `properties/longhands.toml`, `properties/declaration_block.rs` (its tests) | Standard: CSS Anchor Positioning 1 section 6.6 renamed `position-visibility`'s `anchors-valid` and `anchors-visible` to `anchor-valid` and `anchor-visible`, the initial value, and lets a user agent take the old names as legacy value aliases; upstream still parsed and serialized only the old names, so `anchor-visible` was refused. The new names parse and serialize, in the grammar's order; `anchors-visible` parses as the alias of `anchor-visible` and serializes as it, and `anchors-valid`, an optional alias, is not taken | `viper-style::cascade position_visibility::position_visibility_takes_the_anchor_keywords` | Candidate; draft to the owner first | Viper STYLE-POSITION-VISIBILITY-1 | 50 / 59 |
| `animation-sample-replacements` | `stylo`: `matching.rs`, `data.rs`, `traversal.rs`, `invalidation/element/restyle_hints.rs` | Performance: a servo build samples animations in a normal traversal, with no animation-only traversal before it, and upstream asserted that no animation replacement hint reaches one; an embedder that only moved the timeline could restyle an animated element only by matching it or by cascading it from its last rules, after which `process_animations` cascaded its underlying style and, as every set is marked changed, the whole style again: three cascades for one new set of values. In a normal traversal the animation replacement hints now replace the element's transitions and animations levels with the set's values at the context's time before its one cascade, the servo `process_animations` learns whether that replacement was the restyle's only change (`levels_replaced`), and then cascades no underlying style (no other rule and no parent's style changed, so the recorded underlying values hold) and clears the set's changed mark, so that only a change of the set made in that step (a transition started or cancelled) cascades the style again; a pseudo-element's levels are replaced as before | `viper-style cascade::document::sample_tests::each_sampled_case_computes_what_a_restyle_from_scratch_does_without_matching` | Candidate; draft to the owner first | Viper STYLO-ANIMATION-CASCADE-COST-1 | 79 / 0 |
| `background-clip-text-border-area` | `stylo`: `values/specified/background.rs`, `properties/shorthands.rs`, `properties/declaration_block.rs` (its tests); `stylo_static_prefs`: `preferences.toml` | Standard: CSS Backgrounds 4 section 2.8 gives `background-clip` the grammar `<visual-box> | [ border-area || text ]`; upstream parsed `text` in its other build only and `border-area` behind a preference that is off, and had no value for the two together, so servo builds dropped the declaration. Both keywords parse in every build, together as one value in either order serialized `border-area text`, any other combination refused, and the `background` shorthand sets `background-origin` to `border-box` for a value valid only in `background-clip` when no box is given (section 2.12) | `viper-style::cascade background_clip::background_clip_text_and_border_area_compute` | Candidate; draft to the owner first | Viper STYLE-BACKGROUND-CLIP-TEXT-1 | 54 / 121 |
| `keep-equal-style` | `stylo`: `matching.rs`, `properties/properties.mako.rs` | Performance: an incremental restyle whose new style has the old one's values (the same rule node, then every style struct, the custom properties, the flags, the writing mode, the effective zoom, the `attr()` references and the visited style, compared field by field in a destructuring that names every field and over the template's own struct list) keeps the old `Arc`, the primary style's and each eager pseudo-element's, before the damage is computed and before the children cascade. Upstream stored a new, equal `Arc` each time, so each child's style difference compared the parent's whole custom-property map by value, and identity never held across a restyle that changed nothing | `viper-style::cascade equal_styles::a_restyle_that_changes_nothing_keeps_every_style` | Candidate; draft to the owner first | Viper STYLE-INCREMENTAL-PASS-COST-3 | 97 / 0 |
| `keep-old-style` | `stylo`: `keep_old_style.rs` (new), `style_resolver.rs`, `traversal.rs`, `matching.rs`, `data.rs`, `context.rs`, `properties/cascade.rs`, `lib.rs`, `Cargo.toml` | Performance: an element that the traversal matches again to its old rule node, whose other cascade inputs cannot have changed, keeps its old style without a cascade, and each eager pseudo-element under the same rule once its element kept its style. The other inputs: the parent, the layout parent and the elements between them kept their primary `Arc` in this traversal (a new `ElementDataFlags` bit, rewritten on every visit); no recascade-only hint or rule replacement; the old style read no font metrics, container size, tree-counting function or `attr()`; the same visited rules and matching flags; no `@starting-style`; and the embedder's switch on (`StyleSystemOptions::keep_old_styles`, off by default). Builds with debug assertions, or the feature `keep-old-style-checked`, cascade each kept style anyway and require the same values, but for the flags a rule cache hit copies from the style that filled its entry. Upstream cascaded every restyled element, and its rule cache refuses styles that substitute `var()` in a reset property | `viper-style::cascade keep_old_style::a_rematch_to_the_same_rules_keeps_the_style`, and `viper-style::shadow_has moved_slot::a_moved_slots_boxes_follow_the_new_writing_mode` for the elements between the parents | Candidate; draft to the owner first | Viper STYLE-INCREMENTAL-PASS-COST-5 | 657 / 0 |
| `text-decoration-inset-longhand` | `stylo`: `properties/longhands.toml`, `values/computed/text.rs`, `properties/declaration_block.rs` (its tests); `stylo_static_prefs`: `preferences.toml` | Standard: CSS Text Decoration 4's `text-decoration-inset` (section 2.6) sat behind upstream's `layout.unimplemented` preference, which servo builds never set, so an author's inset was dropped and no embedder could shorten a decoration line by it; the gate goes and its percentages parse, so its grammar is the specification's `<length-percentage>{1,2} | auto`, and its `auto` animates as half the decoration's thickness, at least 1px and at most 2px, where upstream's servo value grew with the font size alone | `viper-style::cascade text_decoration_inset::text_decoration_inset_computes_and_animates` | Candidate; draft to the owner first | Viper STYLE-TEXT-DECORATION-INSET-1 | 27 / 55 |
| `has-ancestor-earlier-sibling` | `stylo`: `invalidation/element/relative_selector.rs` | Correctness: a change below a later sibling's subtree that a `:has(~ X Y)` searches (an insertion, or an attribute or state change) climbs, in `invalidate_upwards`'s `AncestorEarlierSibling`, the ancestors on the descendant search path and scans each one's earlier siblings for an anchor. Upstream ended the whole walk at the first earlier sibling off the sibling search path, so an ancestor whose earlier sibling had only been searched as a descendant hid the anchors before every higher ancestor. The scan now ends for that ancestor only, and the climb goes on | `viper-style::cascade_properties an_insertion_deep_in_a_later_sibling_restyles_its_has_anchor` | Candidate; draft to the owner first | Viper STYLE-HAS-SIBLING-DESCENDANT-INSERT-1 | 5 / 0 |
| `light-dark-images` | `stylo_static_prefs`: `preferences.toml`, `src/lib.rs` (its test) | Standard: CSS Color 5's `light-dark()` takes two images wherever an image is expected and computes to the one the element's used color scheme picks, `none` computing to `image(transparent)`; upstream parses and computes that form behind `layout.css.light-dark.images.enabled`, off in servo builds, so a declaration holding it was dropped. The preference is on; the parse and the computed value are upstream's, unchanged | `viper-style::cascade light_dark_images::light_dark_images_compute_by_color_scheme` | Candidate; draft to the owner first | Viper STYLE-LIGHT-DARK-IMAGES-1 | 5 / 2 |
| `servo-pointer-events-svg-values` | `stylo`: `values/specified/ui.rs`, `properties/declaration_block.rs` (its test) | Standard: SVG 2 section 15.6 gives `pointer-events` the values `visiblePainted`, `visibleFill`, `visibleStroke`, `visible`, `painted`, `fill`, `stroke`, `all` and `bounding-box` beside `auto` and `none`; upstream built the first eight in its other build only and `bounding-box` in no build, so a servo build dropped a declaration of any of them and the element kept the inherited value. The eight build in servo builds too and `bounding-box` is added there (the other build keeps upstream's set); each parses case-insensitively and serializes in lowercase, as the derived parser and serializer give | `viper-style::cascade pointer_events::pointer_events_svg_values_compute_and_inherit` | Candidate; draft to the owner first | Viper STYLE-POINTER-EVENTS-SVG-1 | 6 / 35 |
| `exact-quarter-turns` | `stylo`: `values/generics/transform.rs` | Correctness: CSS Transforms 1 section 9 maps `rotate()`, `rotateX()`, `rotateY()`, `rotateZ()` and `rotate3d()` to the rotation matrix of the angle's sine and cosine; upstream took them from `sin` and `cos` of the angle in radians, so a whole multiple of a quarter turn left residue such as 6.1e-17 where the matrix holds 0, and rotations that add up to whole turns did not compose to the identity. An angle that is a whole multiple of 90 degrees, in any unit after its conversion to degrees, now takes the exact sine and cosine (0 and ±1) in euclid's own formula; every other angle takes upstream's path unchanged | `viper-style::cascade quarter_turns::quarter_turns_give_exact_matrices` | Candidate; draft to the owner first | Viper STYLO-EXACT-QUARTER-TURNS-1 | 63 / 58 |
| `overscroll-behavior-ungate` | `stylo`: `properties/longhands.toml`, `properties/shorthands.toml`, `values/specified/box.rs`, `properties/declaration_block.rs` (its tests) | Standard: CSS Overscroll Behavior 1's `overscroll-behavior-x`, `-y`, `-block` and `-inline` and their shorthand `overscroll-behavior` (section 2) sat behind upstream's `layout.unimplemented` preference, which servo builds never set, so an author's `overscroll-behavior: contain` was dropped and no embedder could stop a scroll chain by it; the gate goes for this family alone (the preference still gates 51 other properties, each to be ungated with its implementation), and they parse and compute in servo builds with upstream's values and the specification's `chain` keyword, which upstream lacked | `viper-style::cascade fork_patches::overscroll_behavior_ungate` | Candidate; draft to the owner first | Viper STYLO-OVERSCROLL-UNGATE-1 | 26 / 44 |
| `flow-start-end` | `stylo`: `values/specified/align.rs`, `values/computed/align.rs`, `properties/declaration_block.rs` (its tests) | Standard: CSS Box Alignment's `flow-start` and `flow-end`, value aliases of `flex-start` and `flex-end` and the canonical form of both (CSSWG resolution of 2026-08-05 on w3c/csswg-drafts#14052), which upstream lacks: they parse wherever `flex-start`/`flex-end` do, a specified value keeps the written keyword, a computed value holds only the `flex-*` form, so layout and every other reader of computed values are unchanged, and the resolved value that serializes the computed style is the `flow-*` form, as upstream WPT's css/css-align/parsing pages assert | `viper-style::cascade flow_start_end::flow_start_end_compute_in_their_canonical_form` | Candidate; draft to the owner first | Viper CSS-FLOW-START-END-1 | 149 / 116 |
| `infinite-literal-calc` | `stylo`: `values/mod.rs`, `values/specified/calc.rs`, `values/specified/resolution.rs`, `properties/declaration_block.rs` (its tests) | Standard: CSS Values 4's degenerate numeric constants make an infinite or NaN value a calculation's (`calc(infinity * 1px)`); upstream serialized a literal past `f32`'s range (`1e88px`, overflowed to infinity) as `infinity * 1px`, the inside of a `calc()` without it, which a second parse dropped. A specified value that is not finite now serializes inside `calc()`; a calculation's leaf keeps the bare form, so a calculation serializes as before, and every finite value is unchanged | `viper-style::cascade serialize_round_trips::a_length_past_f32s_range_serializes_inside_calc` | Candidate; draft to the owner first | Viper STYLE-INFINITE-LENGTH-SERIALIZE-1 | 67 / 62 |
| `invalid-selector-nul` | `selectors`: `parser.rs` (and its test) | Standard: CSS Syntax 3's preprocessing reads U+0000 as U+FFFD, which the tokenizer does, but the source text a forgiving selector list keeps for an invalid selector was the raw slice, so `:is(\x0b\0)` serialized with the NUL and parsed again as another selector; the kept text now holds U+FFFD for each NUL | `viper-style::cascade serialize_round_trips::an_invalid_selector_keeps_a_nul_as_u_fffd` | Candidate; draft to the owner first | Viper STYLE-INFINITE-LENGTH-SERIALIZE-1 (for STYLE-SELECTOR-NUL-SERIALIZE-1) | 9 / 17 |
| `general-enclosed-closed` | `stylo`: `parser.rs` (with its tests), `queries/condition.rs`, `stylesheets/supports_rule.rs` | Standard: CSS Syntax 3 closes a block, function, string, comment or URL that the input ends inside, but the source text upstream kept to serialize as written (both `<general-enclosed>` forms, and `@supports`' unknown syntax, declaration and `selector()`) lacked the closers, so the media text `((` serialized as `(()` and again as `(())`: it never settled. `closed_source_text` appends them, by the rules of a custom property's value, with escaped quotes, URL parentheses and backslashes told apart | `viper-style::cascade serialize_round_trips::a_media_query_list_left_open_settles_in_one_round` | Candidate; draft to the owner first | Viper STYLE-INFINITE-LENGTH-SERIALIZE-1 (for STYLE-MEDIA-UNCLOSED-SERIALIZE-1) | 118 / 100 |
| `cross-fade` | `stylo_static_prefs`: `preferences.toml`, `src/lib.rs` (its test) | Standard: CSS Images 4's `cross-fade()` (section 2.6) mixes images and colours by their percentages wherever an image is expected; upstream parses and computes it behind `layout.css.cross-fade.enabled`, off in servo builds, so a declaration holding it was dropped. The preference is on; the parse and the computed value are upstream's, unchanged | `viper-style::cascade cross_fade::cross_fade_parses_and_computes` | Candidate; draft to the owner first | Viper CSS-CROSS-FADE-FORK-1 | 5 / 2 |
| `cross-fade-serialize` | `stylo`: `values/generics/image.rs`, `properties/declaration_block.rs` (its tests) | Standard: CSS Images 4's `<cf-image>` is `[ <image> \| <color> ] && <percentage [0,100]>?`, so its canonical order writes the image before its percentage, as upstream WPT's `css/css-images/cross-fade-computed-value.html` asserts; upstream derived the serializer from the fields' order, the percentage first (`cross-fade(30% red, white)`). The element's `ToCss` is written by hand, the image then the percentage when one was given; the parse, which takes either order, is unchanged | `viper-style::cascade cross_fade::cross_fade_serializes_each_image_before_its_percentage` | Candidate; draft to the owner first | Viper CSS-CROSS-FADE-FORK-1 | 24 / 45 |
| `font-family-css-wide` | `stylo`: `values/computed/font.rs`, `properties/declaration_block.rs` (its tests) | Standard: CSS Fonts 4 section 2.1 excludes every CSS-wide keyword, and `default`, from an unquoted family name; upstream's list predates CSS Cascade 5's `revert-layer`, so `font-family: a, revert-layer` and the `font` value `medium revert-layer` parsed with a family named `revert-layer` (WPT `css/css-font-loading/fontfaceset-load-css-wide-keywords.html`). `revert-layer` now joins the reserved words: alone it is no family name, quoted or followed by more words it is one, as for upstream's other reserved words | `viper-style::cascade font_family_css_wide::css_wide_keywords_and_default_are_no_unquoted_family_name`, and the WPT test above in a document and a worker | Candidate; draft to the owner first | Viper FONT-FAMILY-CSS-WIDE-1 | 6 / 47 |
| `cross-fade-percent-range` | `stylo`: `values/specified/image.rs`, `properties/declaration_block.rs` (its test) | Standard: CSS Images 4 gives a `cross-fade()` image a `<percentage [0,100]>`, so a literal over 100% is a parse error, as WPT `css/css-backgrounds/parsing/background-image-invalid.html` expects (`cross-fade(101% red, green)`); upstream clamped it to 100% (csswg-drafts#5333 is open). A literal over 100% is now refused; a `calc()` still clamps, at computed value, as `cross-fade-computed-value.html` asserts | `viper-style::cascade cross_fade::cross_fade_refuses_a_literal_percentage_over_100` | Candidate; draft to the owner first | Viper CSS-CROSS-FADE-PERCENT-RANGE-1 (riding FONT-FAMILY-CSS-WIDE-1's pin) | 13 / 27 |
| `servo-media-pseudos` | `stylo`: `servo/selector_parser.rs` (with its test), `invalidation/element/element_wrapper.rs` | Standard: Selectors 4 section 10's media state pseudo-classes, `:playing`, `:paused`, `:seeking`, `:buffering`, `:stalled`, `:muted` and `:volume-locked`, which HTML matches from a media element's state; upstream parses them only in its other build mode, so a servo build refused every selector holding one. Servo builds now parse and serialize them with the element state bits `stylo_dom` already has for them (`PAUSED` for both `:playing` and `:paused`, none for `:volume-locked`), and the snapshot matching of Stylo's invalidation, which tells `:playing` from `:paused` by the element's earlier `PAUSED` bit, now runs in servo builds too. Matching the live element stays the embedder's | `viper-style::api fork_patches::servo_media_pseudos_parse_in_servo_names`, and `viper-style::cascade media_pseudos::media_pseudos_parse_match_and_invalidate` once Viper matches them | Candidate; draft to the owner first | Viper CSS-MEDIA-PSEUDOS-FORK-1 (for CSS-MEDIA-PSEUDOS-1) | 37 / 39 |
| `font-src-supported` | `stylo`: `font_face.rs` (with its tests), `stylesheets/supports_rule.rs`; `stylo_static_prefs`: `preferences.toml`, `src/lib.rs` (its test) | Standard: CSS Fonts 4 section 4.3 drops a `src` component whose format or technology the user agent does not support, and makes a list with none left invalid. Upstream's servo build leaves `tech()` unparsed (`layout.css.font-tech.enabled` off), so every component with one failed, and keeps every format, so the parsed and serialized `src` held components a servo build cannot load. The preference is on, and a servo build's `src` parse drops a component whose `format()` is not `collection`, `opentype`, `truetype`, `woff`, `woff2` (or a legacy `-variations` string of the last four) or whose `tech()` names Graphite, SVG glyphs, palette selection or incremental transfer; `@supports font-format()` and `font-tech()` answer from the same sets | `viper-style::font_face_src` (each technology and format, serialized), `viper-text::aat_kerning`, and `viper-exec` `fonts::tests::src_tech` (a face per technology loads) | Candidate; draft to the owner first | Viper FONT-FACE-SRC-PARSE-1 | 80 / 131 |
| `servo-zoom-property` | `stylo`: `properties/longhands.toml`, `properties/declaration_block.rs` (its test); `stylo_static_prefs`: `preferences.toml`, `src/lib.rs` (its test) | Standard: CSS Viewport 1 section 3 defines `zoom` for every user agent, and upstream's servo build already computes it (the effective zoom, absolute lengths multiplied by it, resolved values divided by it), but gated the property behind `layout.unimplemented`, which servo builds never set, so a servo build dropped every `zoom` declaration. It gets its own preference, `layout.css.zoom.enabled` (the one its other build uses), compiled on; `layout.unimplemented` still gates its other properties | `viper-style::cascade fork_patches::servo_zoom_property_computes` | Candidate; draft to the owner first | Viper CSS-ZOOM-1a | 12 / 35 |
| `servo-css-masking` | `stylo`: `properties/longhands.toml`, `properties/shorthands.toml`, `properties/declaration_block.rs` (its test) | Standard: CSS Masking 1's `mask-image`, `mask-mode`, `mask-repeat`, `mask-position` (`mask-position-x` and `-y`), `mask-clip`, `mask-origin`, `mask-size`, `mask-composite` and `mask-type` and the `mask` shorthand, with the Compatibility Standard's `-webkit-` legacy name aliases (section 3.4.1), sat behind upstream's `layout.unimplemented` preference, which servo builds never set, so an author's `mask-image` was dropped, its image never fetched and the box painted unmasked; the gate goes for this family alone (the preference still gates 34 other entries), and they parse and compute in servo builds with upstream's values. Painting a mask stays the embedder's; the embedder may refuse spellings no specification defines (Viper's Basic refuses the unprefixed `mask-position-x` and `-y`) | `viper-style::cascade fork_patches::servo_css_masking` | Candidate; draft to the owner first | Viper STY-FORK-MASK-1 | 44 / 49 |
| `unresolved-url-equality` | `stylo`: `url/servo.rs`, `properties/declaration_block.rs` (its test) | Generic: servo builds' `CssUrl` equality compared only the resolved URL, so two `url()`s that did not resolve (relative ones parsed against a base they cannot join, which an embedder resolves later, as Viper does for `style` attributes) were always equal. Style sharing compares `style` attribute blocks by value, so siblings whose attributes differed only in such a URL shared one style: the second's image was neither fetched nor shown. Two unresolved URLs are now equal only when written alike; resolved ones compare as upstream's. Residual: equal unresolved text compares equal even if the bases differ, no worse than before | `viper-style::cascade fork_patches::unresolved_urls_keep_their_own_text` | Candidate; draft to the owner first | Viper STY-FORK-MASK-1 | 10 / 31 |
| `sheet-ancestor-subject` | `stylo`: `invalidation/stylesheets.rs` | Performance: a sheet change's invalidation keyed a selector with an ancestor combinator on its outermost compound's id, class or tag, as a subtree invalidation, so a new rule `.news .title` restyled the whole subtree of every `.news` element (on npr.org one late sheet restyled all of `body`, about 5,000 elements, 134-158 ms, none of whose values changed). When the subject compound has an id, class or tag too and only descendant, child and sibling combinators lie between the two, the pair is kept instead: an element carrying the subject key restyles when an ancestor carries the ancestor key, each checked in the element's current state and its snapshot, which the walk tracks with a count of the subject keys active above each element. Every element the selector matches carries both, so nothing it matches is missed; a subject of no key, a pseudo-element, `::slotted()` or `::part()` between the keys, and every other case keep upstream's handling | `viper-style::cascade fork_patches::sheet_pairs` (the shapes, same-batch snapshots, CSSOM edits, what the subtree restyle covered), `cascade_properties` (ancestor-key selectors in the grammar) | Candidate; draft to the owner first | Viper STYLE-INVALIDATION-SCOPE-1 | 194 / 0 |
| `registered-custom-transitions` | `stylo`: `servo/animation.rs` | Standard: CSS Properties and Values API 1 section 2.5 animates a registered custom property by its syntax, and CSS Transitions 2 transitions a property whose before and after values interpolate; upstream's `start_transition_if_applicable` takes every custom property as discretely animated (`PropertyDeclarationId::is_discrete_animatable`, its TODO for bug 1885995), so a registered `<length>`, `<color>` or `<number>` never transitioned without `transition-behavior: allow-discrete`. A custom property is now discretely animated only when its two values do not interpolate, which the check that follows decides: registered typed values transition, unregistered and `*` values stay discrete; `transition-property: all` still covers no custom property (the fork's expansion of `all` is longhands only) | `viper-style::cascade fork_patches::registered_transitions` (each syntax at mid-time, from a registered initial value inherited and not, values that do not interpolate, `all`) | Candidate; draft to the owner first | Viper CSS-REGISTER-PROPERTY-1 (PR B) | 10 / 1 |
| `invalid-selector-css-trim` | `selectors`: `parser.rs` (and its tests) | Standard: CSS Syntax 3 section 4.2's whitespace is space, tab and the newlines, but the source text a forgiving selector list keeps for an invalid selector was trimmed with Rust's `str::trim`, which also drops U+000B, U+0085, U+00A0 and the other Unicode spaces; so the invalid `:is(\x0b\u{FFFD}\nh)` was kept as `\u{FFFD}\nh` and parsed again as the valid `:is(\u{FFFD} h)`; the kept text is now trimmed of CSS whitespace only | `viper-style::cascade serialize_round_trips::an_invalid_selector_keeps_non_css_whitespace` | Candidate; draft to the owner first | Viper FUZZ-CSS-INVALID-SELECTOR-TRIM-1 | 2 / 17 |
| `animation-sample-values` | `stylo`: `sample_values.rs` (new), `traversal.rs`, `keep_old_style.rs`, `lib.rs` | Performance: an animation sample that moved only the time cascaded the whole element again with its animation levels replaced (`animation-sample-replacements`), substituting and parsing again every `var()` of its rules: about 35 µs per sampled element, half of a measured page's style traversal (Viper #5810, 56 samples of 53 elements before `load`). When the hint holds the animation replacements alone, the element has no eager pseudo-element or visited style, its last style read no unhinted input, neither rule node holds a transitions level, both animations levels declare the same longhands, all among `opacity`, `transform`, `translate`, `rotate` and `scale` (which no other longhand computes from), no important declaration declares one, and `opacity` is not zero before or after, the new style is the last one with the new rule node and the animations level's declarations applied by their longhands' cascade functions; every other element cascades as before. Builds with debug assertions, or the feature `keep-old-style-checked`, cascade each such style anyway and require the same rules and values | `viper-style cascade::document::sample_tests::a_time_only_sample_sets_the_values_without_a_cascade` | Candidate; draft to the owner first | Viper STYLE-TRAVERSAL-COST-1 | 233 / 0 |
| `precomputed-hash-mix` | `selectors`: `bloom.rs` (`mix_hash`); `stylo`: `selector_map.rs` (with its test) | Performance: `PrecomputedHasher` passed a precomputed hash through as it was, and a string_cache atom of seven bytes or less is stored inline, its precomputed hash being its packed bytes. Short names of one length and first character so shared hashbrown's bucket bits and its 7-bit tag in every precomputed-hash map (the selector map's id, class and local-name buckets, the invalidation maps, the stylesheet invalidation set, the custom-property maps): a map of n of them took O(n^2) to build and each lookup walked one probe chain (on a 24,000-rule sheet of `.c<k> .k<i>` rules, 461 probe groups per lookup and 97% of a 5.4 s restyle; Viper #5977). The hasher now applies `mix_hash`, a bijective 64-bit finalizer (MurmurHash3's `fmix64`), in `write_u64` and `write_u32` | `stylo` `selector_map::precomputed_hashes_of_short_names_spread`; Viper's `viper-style` `cascade` `fork_patches::hash_mix::short_names_spread_over_the_precomputed_hash_maps` and the print-media sheet fixture (an ignored release test) | Report pending (owner, own words); servo/stylo's `main` has the same hasher | Viper STYLO-ATOM-HASH-MIX-1 | 28 / 79 |
| `bloom-hash-mix` | `selectors`: `bloom.rs` (`mix_bloom_hash`), `parser.rs`; `stylo`: `bloom.rs` (with its tests) | Performance: the ancestor filter's keys are a name's 32-bit precomputed hash, for an inline string_cache atom the two halves of its packed bytes folded together, so a short name's first key carried only its length and first character and the 24-bit mask dropped a three-byte name's last one: short absent names were rejected 90.2% to 100% of the time on the measured pages, long ones 100% (Viper #5977). Both ends now take `mix_bloom_hash`, `precomputed-hash-mix`'s `mix_hash` folded to 32 bits: the selectors' ancestor hashes (`collect_selector_hashes`, which the relative-selector filter shares) and the element hashes pushed in (`each_relevant_element_hash`, which `StyleBloom` and the relative-selector filter share) | `stylo` `bloom::bloom_hash_mix_tests`; Viper's `viper-style` `cascade` `fork_patches::hash_mix::short_named_ancestors_reject_absent_names_as_long_ones_do` | Report pending (owner, own words) | Viper STYLO-ATOM-HASH-MIX-1 | 19 / 75 |
| `bloom-attr-hashes-last` | `selectors`: `parser.rs`, `relative_selector/filter.rs`; `stylo`: `servo/selector_parser.rs` | Performance: the style bloom filter holds every ancestor's attribute names but `class`, `id` and `style` (`each_relevant_element_hash`), yet the servo `SelectorImpl` collected no attribute name into a selector's ancestor hashes (`should_collect_attr_hash` defaulted to false; only the other build's impl overrides it), so a selector with an attribute in an ancestor compound never fast-rejected on it (Viper #5966: on a measured page 3,380 checks per load rejected 7.6% of the time, 100% with the names). The servo impl now collects them as the other build's does, and `AncestorHashes::new` collects in two passes, every other kind first and attribute names into the slots left, so no selector loses a type, id, class or namespace hash it kept (27 corpus selectors would have under the nearest-first order). The relative-selector filter keeps one pass | `selectors` `parser::tests::attribute_hashes_take_only_the_slots_the_other_kinds_leave`; Viper's `viper-style` `cascade` `bloom_attributes::ancestor_attribute_names_fast_reject_after_the_other_kinds` and the attribute-in-ancestor matching tests beside it | Candidate; draft to the owner first | Viper STYLE-BLOOM-ATTR-HASHES-1 | 71 / 60 |
| `lazy-pseudo-rules-pub` | `stylo`: `stylist.rs` | Embedder access: `Stylist::lazy_pseudo_rules`, the matching half of `lazily_compute_pseudo_element_style` (whose cascade half, `compute_pseudo_element_style_with_inputs`, is public), is public, so an embedder can match a lazy pseudo-element's rules and take an equal sibling's style before it cascades (Viper #6233: a list's 2,000 equal `::marker` styles each cascaded in full and were then replaced by the previous sibling's, 78% of the measured page's style CPU). Visibility only: no code path changes | Viper's `viper-style` `cascade::pseudo::tests::shared_markers::equal_items_share_without_a_cascade` | Candidate; draft to the owner first | Viper MARKER-STYLE-SIBLING-REUSE-1 | 5 / 0 |
| `servo-contain-intrinsic-size-auto` | `stylo`: `style_adjuster.rs` (with its test), `servo/media_features.rs` (the test device) | Standard: CSSWG issue 8407 resolved that `content-visibility: auto` makes `contain-intrinsic-size` gain `auto` at computed-value time, so a skipped box keeps its last remembered size; upstream's style adjuster does this (`adjust_for_contain_intrinsic_size`) for its other build only, so in servo builds `contain-intrinsic-size: 10px` under `content-visibility: auto` computed to `10px`, not `auto 10px` (WPT `css/css-sizing/contain-intrinsic-size/auto-013.html`; Viper #6254). It runs in every build, with the same body | `stylo` `style_adjuster::servo_contain_intrinsic_size_auto_tests`; Viper's `viper-style` `cascade` `fork_patches::cv_auto_intrinsic::content_visibility_auto_adds_auto_to_contain_intrinsic_size` | Report pending (owner, own words) | Viper STYLE-CV-AUTO-INTRINSIC-AUTO-1 | 9 / 55 |
| `initial-values-order` | `stylo`: `stylist.rs` (with its test) | Determinism: `Stylist::rebuild_initial_values_for_custom_properties` filled the registered custom properties' initial values in the iteration order of the script registry and of each origin's `@property` registrations, both precomputed-hash maps. Their order follows the names' hashes and each map's insertion history, so two rebuilds of the same registrations could list the initial values in another order. `CustomPropertiesMap`'s equality reads order, so every element whose map came from them read as changed: after Viper's `precomputed-hash-mix` changed the hashes, a page registering 30 properties (Viper #6246, heavy-weather) restyled 9 to 18 elements a load for nothing, and Viper's from-scratch check found 739 such differences a load with every value equal. The initial values are now built by name, script registrations first, as before | `viper-style::cascade fork_patches::initial_values_order::registered_initial_values_are_built_by_name` | Not offered: upstream's AI usage policy forbids LLM-written code and prose; report pending (owner, own words) | Viper STYLE-SCRATCH-CUSTOM-PROPS-1 | 11 / 26 |
| `reset-struct-share` | `stylo`: `reset_struct_share.rs` (new, with its tests), `properties/cascade.rs`, `properties/properties.mako.rs`, `properties/data.py`, `stylist.rs`, `lib.rs` | Memory: a cascade gives a style its own copy of a reset struct as soon as it sets one of the struct's longhands (`StyleStructRef::mutate`), whatever the value, and the rule cache, keyed by the whole rule node, living for one traversal and refusing any style whose reset property takes `var()`, can't share them. So a universal reset rule (`*, ::before, ::after { box-sizing: border-box; border: 0 solid; margin: 0; padding: 0 }`) gave every distinct style its own position, box, border, padding, margin and outline structs, against tens of distinct values (Viper #5940: heavy-weather 2,061 KiB of those copies, 186 KiB by value; heavy-npr 2,385 against 191). When the embedder turns it on (`Stylist::set_reset_struct_share`), each shared reset struct a style owns at the cascade's end, after the adjuster, the rule cache's bookkeeping and the flags, is swapped for an equal `Arc`: the default style's, the parent's, or one a per-stylist table holds under the key of the declarations that set it. `PartialEq` decides every share; the key only finds candidates (at most four a key). The embedder prunes the values no style holds after each traversal. Off, nothing changes | `stylo` `reset_struct_share::tests`; Viper's `viper-style` `cascade` `fork_patches::reset_struct_share` (four tests, among them a block changed in place through the CSSOM) | Viper's own; no upstream report | Viper STYLE-RESET-STRUCT-SHARE-1 | 358 / 61 |
| `overflow-clip-margin-negative` | `stylo`: `values/specified/box.rs`, `values/computed/box.rs`, `properties/declaration_block.rs` (its test) | Standard: the CSSWG resolved on 2025-01-30 (w3c/csswg-drafts#11355) to "allow negative lengths in overflow-clip-margin, with the obvious effect", tested by WPT's `css/css-overflow/parsing/overflow-clip-margin.html` (`-10px`, `content-box -10px`, `calc(-50px)`) and the reftests `overflow-clip-margin-016`/`017`; upstream kept the older `<visual-box> \|\| <length [0,∞]>`, so a negative declaration was dropped and the cascaded value stayed (Viper #6119 measured 120 by 120 where Chrome 158 gives 100 by 100). The specified and computed offset is a `<length>` of either sign; the visual box, the serialization and the animation are upstream's | `stylo` `overflow_clip_margin_negative_tests`; Viper's `viper-style` `cascade` `fork_patches::overflow_clip_margin_negative::a_negative_overflow_clip_margin_computes` | Viper's own; no upstream report | Viper STYLE-OVERFLOW-CLIP-MARGIN-NEGATIVE-1 | 16 / 31 |
| `keyframe-extrapolation` | `stylo`: `servo/animation.rs` (with its tests) | Standard: Web Animations 1 section 5.3.4 samples a keyframe effect at its transformed progress, which an easing such as `cubic-bezier(0, 1.83, 1, 1.83)` takes outside `[0, 1]`: before 0 the first keyframe interval and past 1 the last one extrapolate. Viper applies an effect's easing (`Element.animate()`) itself and wrote the result as the paused progress, which the sampler clamps to the end keyframe past 1 and fills (or drops) below 0, so `contain-intrinsic-size` from `20px 40px` to `30px 50px` at 1.5 read `30px 50px`, not `35px 55px` (WPT `css/css-sizing/contain-intrinsic-size/animation/contain-intrinsic-size-interpolation.html`, `css/css-viewport/animations/zoom-interpolation.html`; Viper #6347). CSS Animations already extrapolate, through a keyframe's timing function. `Animation::extrapolated_progress`, which the embedder sets on a paused animation that has a value, takes the sampler to that interval, each property's own, interpolated past its end with its start keyframe's easing; every type's `Animate` decides its value, as for CSS Animations | `stylo` `servo::animation::keyframe_extrapolation_tests`; Viper's `viper-style` `animation::script::tests::an_overshooting_easing_extrapolates_the_keyframes` | Not offered: upstream's AI usage policy forbids LLM-written code and prose; Viper's own, no upstream report | Viper WEB-ANIMATIONS-KEYFRAME-EXTRAPOLATION-1 | 63 / 85 |
| `thread-cache-release` | `stylo`: `thread_cache.rs` (new, with its tests), `bloom.rs`, `sharing/mod.rs`, `lib.rs` | Memory: upstream leaks its bloom filter and style-sharing cache (`Box::leak` behind a thread-local `&'static`), 34.2 KiB a thread, once per thread that styles, because a thread pool's workers may not run thread-local destructors. An embedder that styles on many threads holds them all while idle (Viper #6300: 15 to 17 threads on the heavy pages, 0.4 to 0.6 MiB), and the caches of every thread that exits stay leaked (17 retired frame threads on one page, 582 KiB; about 28 KiB per navigation). Each thread's two caches sit in slots its thread-local holds and a process registry holds weakly: a take moves the cache out (making it when the slot is empty) and its guard puts it back, the thread's exit frees them, and `thread_cache::release_idle` frees from any thread every cache no traversal holds. A second take on one thread makes its own cache instead of panicking. Replaces `thread-cache-miri-root` (section "Retired patches"): nothing is leaked, so Miri's leak check needs no exemption | `stylo` `thread_cache::tests`; Viper's `viper-style` `cascade` `fork_patches::thread_cache_release` and the gate step `miri` | Viper's own; no upstream report | Viper STYLE-THREAD-CACHES-IDLE-1 | 160 / 67 |
| `sharing-parent-index` | `stylo`: `sharing/by_parent.rs` (new, with its tests), `sharing/mod.rs`, `sharing/checks.rs` | Performance: a style can be shared only between elements whose parents hold the same style `Arc`, and most candidates of the style-sharing cache fail that test: 126,608 of 156,573 on a page of 16,142 elements, where the sharing lookup was 28% of the first style (Viper #6784). Upstream's list linked the candidates, so each miss loaded one, and each candidate that passed had both parents found and borrowed again and its state asked of the tree again. The candidates' parent-style addresses now lie in one small array that both lookups (`share_style_if_possible`, `lookup_by_rules`) walk first, and an element's parent, state and animations are read once per target and kept with a candidate. The order of the tests, the hit moved to the front and the candidate evicted are upstream's, so the same elements share | `stylo` `sharing::by_parent::tests`; Viper's `viper-style` `cascade` `fork_patches::sharing_parent_index` | Viper's own; no upstream report | Viper STYLE-FIRST-PASS-COST-1 | 178 / 74 |
| `eager-pseudo-skip` | `stylo`: `style_resolver.rs` (with its tests), `stylist.rs` | Performance: a servo build matches five eager pseudo-elements for every matched element and cascades each one some rule matches, then drops a `::before` or `::after` whose `content` generates nothing. A sheet that names every `::before` and `::after` (`*, ::before, ::after { … }`) so has a style computed and dropped for almost every element: 1,554 of 1,608 pseudo-element cascades on a news front page, and on two other pages 97 and 98% of the matchings found no rule (Viper #6784). A `::before` or `::after` is now dropped before its cascade when every `content` its rules declare, at any origin and importance, is written `none` or `normal`; and a pseudo-element that no rule applying to the element names is not matched unless it has its own animations. A caller that forces the pseudo-elements gets every style as before. Builds with debug assertions, or the feature `keep-old-style-checked`, cascade each dropped one and require no content | `stylo` `style_resolver::eager_pseudo_skip_tests`; Viper's `viper-style` `cascade` `fork_patches::eager_pseudo_skip` | Viper's own; no upstream report | Viper STYLE-FIRST-PASS-COST-1 | 121 / 59 |
| `has-compound-state-reset` | `stylo`: `invalidation/element/invalidation_map.rs` (with its tests) | Correctness: a `:has()` argument's compounds are filed right to left for invalidation, and the collector kept what it had noted of one compound for the next: once a compound was filed under an id, a class, an attribute or a tree-structural state, a compound to its left with a type alone, or none, was never filed. Under `div:has(section ~ .c)` a `section` inserted before a `.c` restyled nothing. Each compound now starts unfiled | `stylo` `invalidation::element::invalidation_map::has_compound_state_reset_tests`; Viper's `viper-style` `cascade` `fork_patches::has_compound_state` | A backport of upstream's `a971ee94` (2026-11-09, after `v0.22.0`): retired by the next base that holds it | Viper STYLE-HAS-TYPE-COMPOUND-DEPS-1 | 6 / 59 |
| `has-next-sibling-stand-in` | `stylo`: `invalidation/element/relative_selector.rs` | Correctness: the walk from an inserted element skips a `:has()` compound when a sibling of the element matches it too and so stands in for it, the previous sibling or, without one, the next. Under a compound with `~` or `+` to its right the next sibling cannot: what follows the element need not follow that sibling. Under `div:has(.a ~ .c)` an `.a` inserted before a lone `.a.c` restyled nothing. Only a previous sibling stands in for such a compound now | Viper's `viper-style` `cascade` `fork_patches::has_compound_state` and `cascade_properties an_element_inserted_before_its_stand_in_restyles_the_has_anchor` | Upstream's main has the same code (2026-12-25). Candidate; draft to the owner first | Viper STYLE-HAS-TYPE-COMPOUND-DEPS-1 | 13 / 0 |
| `container-query-dependencies` | `stylo`: `style_resolver.rs`, `data.rs`, `sharing/mod.rs`, `sample_values.rs`, `properties_and_values/value.rs`, `queries/condition.rs`, `stylesheets/container_rule.rs`, `stylist.rs`, `context.rs`, `matching.rs` | Standard: CSS Conditional 5 sections 5 and 6.2. The container conditions that an element's eager pseudo-elements evaluated are kept when no rule matched (a `::before` that only a container query generates left no style to say so, and never appeared); a size container whose pseudo-elements read its size shares no style with a sibling; a `style()` query compares values whichever of them came through `attr()`; an embedder may name the custom properties the document's `style()` queries read, and a change of another one matches no reader again | Viper's `viper-style` `cascade` `style_queries` and `containers`; `viper-layout` `incremental` `containers::a_before_only_a_size_query_generates_has_its_box_at_once` | Not offered: upstream's AI usage policy forbids LLM-written code and prose; Viper's own, no upstream report | Viper CONTAINER-STYLE-QUERY-INVALIDATION-1 | 250 / 0 |
| `shorthand-early-out` | `stylo`: `properties/declaration_block.rs` (with its tests) | Speed: serializing a declaration block (CSSOM section 6.7.2) asks, for each longhand's shorthands, whether the block declares all of the shorthand's longhands. Upstream first collects every one of them, each checked for its preference, and compares the set. Nearly every longhand maps to `all`, so every serialization of any block walks the hundreds of longhands of `all` once (upstream's own note at `LonghandId::shorthands` names this). The walk now stops at the first longhand the block does not declare. The answer, and so every serialization, is unchanged | `stylo` `properties::declaration_block::shorthand_early_out_tests`; Viper's `viper-style` `cascade` `fork_patches::shorthand_early_out` | Not offered: upstream's AI usage policy forbids LLM-written code and prose; Viper's own, no upstream report | Viper CSSOM-STYLE-WRITE-COST-1 | 22 / 52 |
| `keyframes-display` | `stylo`: `servo/animation.rs` (with its tests), `matching.rs`, `style_resolver.rs`; `stylo_static_prefs`: `preferences.toml` | Standard: CSS Display 4 ("Animating and Interpolating display") animates `display` discretely, `none` held only at the end it belongs to, and CSS Animations 2 ("Owning element") ends an element's animations only when its `display` is `none` without them. Upstream's servo build dropped `display` from every `@keyframes`, so a keyframed `display: none` never hid anything. `display` now stays in keyframes, and the preference that also decides its interpolation is on; the set records whether the element is `display: none` without animations, for the embedder to end them; an element that is, and was not displayed before the restyle, starts none, and one displayed again starts each anew; a `::before` or `::after` that is `display: none` and animates, or names animations, keeps its style, whose loss would cancel them; and an infinite animation keeps its iterations over an update from style, which each hiding makes | `stylo` `servo::animation::keyframes_display_tests`; Viper's `viper-style` `animation::updates::tests::keyframes_display` | Not offered: upstream's AI usage policy forbids LLM-written code and prose; Viper's own, no upstream report | Viper KEYFRAMES-DISPLAY-1 | 72 / 67 |
| `slotted-pseudo-elements` | `stylo`: `servo/selector_parser.rs` (with its tests) | Standard: CSS Shadow 1 section 3.2.4 lets a tree-abiding pseudo-element follow `::slotted()`. The selector parser asks each pseudo-element `valid_after_slotted`, whose default is no; upstream answers it in one of its two builds and not in the servo one, so every rule such as `::slotted(.icon)::before` was dropped as invalid. The servo half answers it now: yes for the pseudo-elements CSS Pseudo-Elements 4 names tree-abiding, for the element-backed ones, for those their specifications call fully styleable, and for `::picker()`; no for the highlights, `::first-line`, `::first-letter`, `::column`, `::color-swatch` and names an embedder adds | `stylo` `servo::selector_parser::slotted_pseudo_elements_tests`; Viper's `viper-style` `cascade` `fork_patches::slotted_pseudos` | Not offered: upstream's AI usage policy forbids LLM-written code and prose; upstream's main has the same default (2026-12-27); no upstream report | Viper STYLE-SLOTTED-PSEUDO-1 | 32 / 83 |
| `lazy-declaration-blocks` | `stylo`: `properties/declaration_block/deferred.rs` (new, with its tests), `properties/declaration_block.rs`, `stylesheets/rule_parser.rs`, `stylesheets/stylesheet.rs`, `stylesheets/mod.rs`, `stylesheets/parse_options.rs` (a test), `stylist.rs` | Speed and memory: a sheet's parse builds every style rule's declarations, though on Viper's measured pages 59 to 94% of style rules never match an element (Viper #5771, CSS step 0b); with this patch a sheet parse takes 0.44 to 0.73 of the eager one's instructions, and a document's first styling, its matching blocks' parse included, 0.62 to 0.99, and leaves 1.3 to 2.7 MiB less style heap on the five heaviest (Viper #6556, 14 pages). An embedder that shares the sheet's text (`SourceText::Shared`, an `Arc<str>`; a plain `&str` parses eagerly, as upstream) gets a style rule whose block holds only declarations skimmed to its end and kept as a range of that text, never copied; its first read parses that range with the sheet's context, the rule's nesting context and the nesting allowance the eager parse had left, so every read sees the block an eager parse builds. Not deferred: a block with a nested rule or an at-rule, any block of a parse with an error reporter or sanitization, inserted rules and `style` attributes. The sheet's use counters miss a deferred block's properties, and its declaration count before the read is the declarations its text names. `may_declare` tells from a deferred block's text whether it may declare one of some longhands, so a reader that asks every rule of a sheet parses few | `stylo` `properties::declaration_block::deferred::tests`; Viper's `viper-style` `cascade::document::lazy_blocks_tests` | Viper's own; no upstream report | Viper CSS-LAZY-RULE-BODIES-1 (#6556) | 558 / 375 |
| `invalidation-sibling-marks` | `selectors`: `matching.rs`; `stylo`: `invalidation/element/state_and_attributes.rs`, `invalidation/element/invalidator.rs`, `invalidation/element/element_wrapper.rs` | Correctness: matching flags an element's parent when it tries a sibling combinator, and an embedder restyles the later siblings of an inserted element only under a flagged parent. An invalidation matched without flags, so under `.a + .b` an element given the class `b`, which matched nothing yet, left its parent unflagged, and an `.a` inserted before it later restyled nothing. Under `.x .a + .b` an ancestor given the class `x` did the same, as the filter of ancestors had rejected the rule before the flag. The changed element is matched with flags now, and the walk below it flags the parent of each element that matches the compound right of a sibling combinator it comes to | Viper's `viper-style` `cascade` `fork_patches::sibling_marks` and `child_list_properties` | Viper's own; no upstream report | Viper STYLE-SIBLING-INSERT-AFTER-CHANGE-1 (#7410) | 62 / 0 |
| `layout-parent-writing-mode` | `stylo`: `matching.rs` | Correctness: an inline box whose `writing-mode` differs from its layout parent's computes to `inline-block`. Below a `display: contents` element (a slot too) that parent is a box further out, and a change of its `writing-mode`, or an element between them turning to `display: contents`, reached the box only through the `display: contents` element's own style. Where that style stayed equal, the cascade stopped there and the box kept its old `display`. An element whose `writing-mode` changes, or that becomes or stops being `display: contents`, now recascades its subtree | Viper's `viper-style` `cascade` `keep_old_style::a_layout_parents_writing_mode_passes_a_contents_element` and `keep_old_style::an_element_turned_to_contents_passes_the_next_writing_mode` | Viper's own; no upstream report | Viper STYLE-KEPT-STYLE-PARENT-CHECK-1 (#7376) | 23 / 0 |
| `sheet-attribute-keys` | `stylo`: `invalidation/stylesheets.rs` (with its tests) | Performance: a sheet change's invalidation keyed a selector on an id, a class or a tag only, so one selector of attributes alone, such as `[data-x]`, made the whole document invalid (Viper #6888: on a measured page a late sheet of such selectors, none of which matched an element, matched all 1,182 elements again, in 9.5 ms; 1 to 4 elements and 3.3 ms with the patch). A compound with no other key is now keyed on its first attribute's name, filed as a local name is, on its own and in `sheet-ancestor-subject`'s pairs. For a set that keys on an attribute, the walk looks up each attribute an element carries now or that changed since its snapshot. A selector upstream keys keeps its key | `stylo` `invalidation::stylesheets::sheet_attribute_keys_tests`; Viper's `viper-style` `cascade` `fork_patches::attribute_keys` and `cascade_properties` (attribute selectors in the grammar) | Viper's own; no upstream report | Viper ATTR-SELECTOR-SHEET-MATCH-COST-1 | 67 / 81 |
| `empty-value-equal` | `stylo`: `custom_properties.rs` (with its tests) | Performance: two custom property values are compared by their text, and a property with no value (`--x: ;`) has an empty one. An empty `String`'s pointer is dangling, and on x86-64 processors with AVX-512 glibc's `memcmp` of no bytes then takes about 93 ns, against 2 ns with mapped pointers (Viper #7690: about 460,000 such compares in one load of a measured page, 1.9% of its page thread by the count). The lengths are compared first and the bytes only when there are any | `stylo` `custom_properties::empty_value_equal_tests`; Viper's `viper-style` `cascade` `fork_patches::empty_values` | Viper's own; no upstream report | Viper MEMCMP-EMPTY-ASSIST-1 | 5 / 30 |
"Lines" counts added lines in the patched file, comments included, above
and inside the test module. The `miri` proof is Viper's gate step `miri`, which runs
`viper-style`'s API tests (selectors over Viper's DOM, through these thin
arcs) and library tests under Stacked Borrows and under Tree Borrows; since
Viper's V10b part 1 the library tests include two that restyle a document,
through the stylist, the rule tree and the style builder.

## Known unpatched sites

Sites with the same fault as a patch above that no Viper path reaches yet.
Each is recorded in Viper's deferred-cases register with an owner, and
must be patched (with a fork test or a Viper proof under Miri) before
anything makes it reachable.

| Site | Fault | Why unreachable now | Viper register entry |
| --- | --- | --- | --- |
| (none) | | | |

Since Viper V10b-10a (2026-10-24) no site is listed: its last one,
`ComputedValues::to_arc`, reached by the container lookup once servo builds
parse `@container`, was removed by `to-arc-provenance`, and the register
entry `adr:style-container-to-arc` closed.

## Patch `servo-arc-provenance`

Problem, change, every spot, the Miri commands and the before/after results:
[`servo_arc/PATCHES.md`](servo_arc/PATCHES.md). Fork tests:
`arc_borrow_clone_arc_and_with_arc`, `arc_into_raw_from_raw`,
`arc_union_clone_and_drop`, `thin_arc_union_clone_and_drop`,
`arc_borrow_traits_unchanged`, `unique_thin_arc_mutation` and
`unique_arc_new_uninit`. Commits on `viper/servo-arc-provenance`:
`93f27d32` (tests), `34518d1e` (fix), `b231290d` (ledger), `7a13cd06`
(coverage tests).

## Patch `servo-arc-header-slice`

- **Problem.** `HeaderSlice::slice`, `slice_mut`, `UniqueArc::data_mut` and
  `HeaderSlice`'s `Drop` reached the items through a pointer derived from a
  reference to the sized `HeaderSlice`, which ends where the items begin.
  Stacked Borrows rejects every such access for a thin arc with items; Tree
  Borrows accepts it.
- **Change.** The only constructor exposes the provenance of the whole
  allocation; `HeaderSlice::data` and `data_mut` take the address of `data`
  with that exposed provenance. The struct and its layout stay upstream's
  (`len` is stored), so public signatures, auto traits and swap behaviour
  are unchanged. Limit: Miri checks item accesses through exposed
  (wildcard) provenance, so aliasing among item accesses is checked less
  strictly; bounds, liveness and initialization are still checked.
- **History.** The first design (commit `e9c48256`) stored an `end` pointer
  instead of `len`; a safe `swap` of two values moved it, which broke even
  equal lengths. It was replaced before any Viper merge pinned it.
- **Spots.** `servo_arc/PATCHES.md`, section "Patch `servo-arc-header-slice`".
- **References.** [servo/stylo#210](https://github.com/servo/stylo/issues/210).
- **Fork tests.** `header_slice_layout_unchanged`,
  `header_slice_len_for_item_sizes`,
  `header_slice_slice_mut_and_data_mut_round_trip`,
  `header_slice_drops_every_item_once`,
  `header_slice_swap_of_equal_lengths_stays_sound`,
  `header_slice_refuses_zero_sized_items` and
  `header_slice_auto_traits_unchanged`, plus every existing test. All 17
  pass `cargo test` and Miri under both models.
- **Commands.** `cargo test -p servo_arc`, then
  `cargo +nightly-2026-10-08 miri test -p servo_arc`, with and without
  `MIRIFLAGS=-Zmiri-tree-borrows`.

## Patch `selectors-attr-flag-hook`

- **Problem.** Selectors 4 defines the `s` attribute flag (explicitly
  case-sensitive values); `selectors` parses it unconditionally. Chrome 154
  rejects it, as measured on Viper's selector goldens (`attr-flag-s`,
  `attr-flag-s-nested`, `attr-flag-s-forgiving`, captured headful): in
  `querySelectorAll`, `[a=b s]` throws a `SyntaxError`, and inside a
  forgiving list, `:is([a=b s], p)`, only that selector is dropped. Viper
  had refused the flag after parsing, which turned the whole forgiving list
  into an error (its golden case `attr-flag-s-forgiving`).
- **Change.** A new provided method of `selectors::Parser`,
  `parse_case_sensitive_attribute_flag(&self) -> bool`, default `true`, so
  every existing parser (Stylo's own included) behaves as upstream.
  `parse_attribute_selector` passes it to `parse_attribute_flags`, which
  treats `s` as an unexpected token when it is `false`, exactly like an
  unknown flag; the forgiving-list machinery then handles the error as for
  any invalid selector. Viper's DOM selector parser returns `false`.
- **Spots.** `selectors/parser.rs`: the trait method, the call in
  `parse_attribute_selector`, the guard in `parse_attribute_flags`, and the
  test parser's switch.
- **References.** [Selectors 4, attribute case-sensitivity](https://drafts.csswg.org/selectors-4/#attribute-case).
- **Fork tests.** `attr_flag_hook_default_accepts_s`,
  `attr_flag_hook_refuses_s_while_parsing` and
  `attr_flag_hook_lets_forgiving_lists_drop_the_item`, plus every existing
  test: all 16 `selectors` tests pass.
- **Commands.** `cargo test -p selectors`.
- **Upstream.** Generic (it changes no default), so a candidate; a draft goes
  to the Viper owner first, and nothing is sent without the owner's
  go-ahead.

## Patch `element-data-checked`

- **Problem.** `ElementDataWrapper` holds Stylo's per-element data in an
  `UnsafeCell`. Its `borrow` and `borrow_mut` are safe functions returning
  `&ElementData` and `&mut ElementData`; the `AtomicRefCell` flag that
  guards them exists only under `debug_assertions`. In a release build two
  `borrow_mut` calls on one wrapper alias `&mut` from safe code, which is
  undefined behaviour.
- **Change.** The flag and the guards in `ElementDataRef` and
  `ElementDataMut` exist in every build: a conflicting borrow panics, as
  `AtomicRefCell` does, and the new `try_borrow` and `try_borrow_mut`
  return `None` instead. One word per wrapper and an atomic operation per
  borrow in release builds. Viper's side tables use `try_borrow` and
  `try_borrow_mut` only, so a conflict never panics there.
- **Spots.** `style/data.rs`: the import, the `refcell` field, the guards
  of `ElementDataRef` and `ElementDataMut`, `borrow`, `borrow_mut`, the new
  `try_borrow` and `try_borrow_mut`, and the test module.
- **Fork tests.** `element_data_checked_try_borrow_mut_refuses_a_second_borrow`
  and `element_data_checked_borrow_mut_panics_on_a_second_borrow`, in debug
  and release builds; all 10 `stylo` library tests pass.
- **Commands.** `cargo test -p stylo --lib` and
  `cargo test --release -p stylo --lib element_data`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `dom-apis-local-name`

- **Problem.** `style::dom_apis::query_selector` has fast paths for a
  selector that is a lone type selector and for a type selector in the
  rightmost compound. Both compared `TElement::local_name()` with the
  selector's name for equality, while selector matching itself
  (`matches_local_name`) asks `Element::has_local_name`. An embedder whose
  `has_local_name` is not plain equality got different results from the
  fast and the slow paths. Viper's compares the names of non-HTML elements
  ASCII case-insensitively, as Chrome 154 does in HTML documents
  (`foreignobject` and `foreignObject` both match SVG's `foreignObject`),
  so its selector goldens `svg-lower-case-name` and `svg-upper-case-name`
  failed through the fast path.
- **Change.** Both spots call `has_local_name` with the name
  `select_name` picks, as `matches_local_name` does. For an embedder whose
  `has_local_name` is equality (Gecko, Servo) nothing changes.
- **Spots.** `style/dom_apis.rs`: `query_selector_single_query`
  (`Component::LocalName`) and `query_selector_fast`
  (`SimpleFilter::LocalName`).
- **Fork tests.** None in the fork: exercising `dom_apis` needs a
  `TElement` implementation, which the fork does not have. The Viper proof
  covers it: the named test above and the whole selector golden suite run
  through `dom_apis`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `chrome-prefs`

- **Problem.** Stylo reads its preferences from process-wide atomics with
  compiled defaults that `set_pref!` can change at run time. Viper never
  changes a preference at run time (its gate step `style-policy` refuses
  `set_pref!` in Viper's sources), so the defaults must be Chrome's where
  Viper relies on them. Upstream's servo defaults leave `:has()`,
  `:nth-child(An+B of S)` and grid layout off, and `layout.threads = -1`
  starts a style thread pool of up to six threads on first use.
- **Change.** In `preferences.toml`: `layout.threads` 0 (no pool even if
  one were forced; Viper styles sequentially on its engine thread),
  `layout.css.has-selector.enabled`, `layout.css.nth-child-of.enabled` and
  `layout.grid.enabled` true. Each line carries the marker and names its
  Viper proof. `test_basic_preferences` now expects `layout.threads` 0.
- **Extension (Viper V13b part 2f1).** `layout.writing-mode.enabled` and
  `layout.css.grid-template-subgrid-value.enabled` true: upstream's servo
  defaults leave the `writing-mode` property out and refuse `subgrid` in
  `grid-template-columns` and `-rows`, so both declarations were dropped,
  every writing mode computed to `horizontal-tb` and a subgrid had no
  explicit tracks; Chrome 154 computes both (owner decision of 2026-10-14
  in Viper's ADR 0023). `test_basic_preferences` also expects the two
  values. In Viper's layout corpus (development split) the change loses no
  value: `block-18-vertical-rl` gains 24 values at each of its two
  viewports (156 to 180 of 263) and `grid-19-subgrid` is unchanged, since
  Viper's conversion already gave `subgrid` no explicit tracks. Laying out
  vertical modes and subgrids is still Viper's work, not the patch's.
- **Extension (Viper V10b-6), moved.** `layout.container-queries.enabled`
  true, so `container-type` and `container-name` parse. Since Viper
  V10b-10a the line is `servo-container-queries`' (standard container
  queries), with its marker, test line and proof.
- **Spots.** `stylo_static_prefs/preferences.toml` (six values) and
  `stylo_static_prefs/src/lib.rs` (the test's expectations).
- **Fork tests.** `test_basic_preferences`.
- **Viper proofs.** `chrome_prefs_defaults` (the six values) in the gate's
  patch proofs, and Viper's cascade tests `has_in_a_stylesheet`,
  `nth_child_of_in_a_stylesheet` and `display_grid_is_accepted`, the
  thread test `restyle_spawns_no_thread`, and since V13b part 2f1
  `chrome_prefs_writing_mode_and_subgrid_compute` (a stylesheet's
  `writing-mode: vertical-rl` and `grid-template-columns: subgrid` are
  computed); since V10b-6 `chrome_layout_properties_parse_and_compute`
  computes `container-type` (the preference's assertion moved to
  `servo_container_queries_evaluate` with the line).
- **Commands.** `cargo test -p stylo_static_prefs`.
- **Upstream.** Chrome-specific defaults, so not offered.

## Patch `chrome-font-size-precision`

- **Problem.** Chrome 154 keeps a computed font size as computed:
  `font-size: 1.17em` of 16px is 18.72px, `smaller` of 16px is 13.3333px
  and `28.8px` is 28.8px. Stylo's `FontSize::to_computed_value_against`
  quantized every computed size to 10 bits of precision
  (`quantize_font_size`, Gecko's behaviour, which limits the number of
  font instances Gecko creates), giving 18.7188px, 13.3281px and 28.8125px,
  and shifting every em length and line height derived from them.
- **Change.** Servo builds keep the exact size; Gecko builds still quantize.
- **Spots.** `style/values/specified/font.rs`: the end of
  `to_computed_value_against`.
- **Fork tests.** None: a computed font size needs a full style context,
  which the fork's tests do not build. All 12 `stylo` library tests pass.
- **Viper proofs.** `chrome_font_size_precision` (the cascade test binary)
  and the computed-value golden suite (headings, `small`, `big`, `sub`,
  `sup` and the em margins of headings).
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Chrome-specific, so not offered.

## Patch `chrome-display-ruby`

- **Problem.** Chrome 154 parses `display: ruby` and `display: ruby-text`,
  which its user-agent sheet gives `ruby` and `rt` inside a `ruby`, and
  reports them as computed values. Stylo parsed them, and had their display
  types, in Gecko builds only, so servo builds dropped the declarations.
- **Change.** In servo builds too: `DisplayOutside::InternalRuby`,
  `DisplayInside::Ruby` and `RubyText`, the constants `Display::Ruby` and
  `Display::RubyText`, ruby's inline default outside type, the keywords
  `ruby` and `ruby-text`, and the `block ruby` serialization. `ruby-base`,
  `ruby-base-container` and `ruby-text-container`, which Chrome refuses,
  and Gecko's ruby style adjustments (`adjust_for_ruby`) stay Gecko-only.
- **Spots.** `style/values/specified/box.rs`: the two display enums,
  `default_display_outside`, two constants, `DisplayKeyword::parse`,
  `Display::to_css` and the test module.
- **Fork tests.** `chrome_display_ruby_parses_ruby_and_ruby_text`; all 12
  `stylo` library tests pass.
- **Viper proofs.** `chrome_display_ruby` (the cascade test binary) and the
  computed-value goldens `ua-text-display` and `ua-line-height-display`.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Chrome-specific, so not offered.

## Patch `owned-slice-into-raw`

- **Problem.** `impl From<Box<[T]>> for OwnedSlice<T>` took the items'
  pointer with `b.as_mut_ptr()` and then moved `b` into `mem::forget`.
  Under Stacked Borrows that move retags the box as unique, which
  invalidates the pointer taken before, so every later access through the
  `OwnedSlice` is undefined behaviour. Miri reports it whenever Stylo parses
  a `calc()` expression (`style/values/generics/calc.rs` stores the
  children of a sum in an `OwnedSlice`); Viper's user-agent sheet has one.
  Tree Borrows accepts the code.
- **Change.** `Box::into_raw` hands the allocation over without a move.
- **Spots.** `style_traits/owned_slice.rs`: `From<Box<[T]>>` and a test
  module.
- **Fork tests.** `owned_slice_from_box_reads_and_writes_its_items`, under
  Miri on both models (it fails under Stacked Borrows without the fix), and
  `cargo test -p stylo_traits`.
- **Viper proof.** `miri`: Viper's `viper-style` library tests parse its
  user-agent sheet under both models.
- **Commands.** `cargo test -p stylo_traits`;
  `cargo +nightly miri test -p stylo_traits owned_slice` with and without
  `MIRIFLAGS=-Zmiri-tree-borrows`.
- **Upstream.** A generic soundness fix: candidate, draft to the owner
  first.

## Patch `style-struct-arc-borrow`

- **Problem.** `StyleBuilder` starts from the parent's (or the default)
  style structs without cloning them: `StyleStructRef::Borrowed(&'a T)`.
  `StyleStructRef::build` turned such a reference back into an `Arc` with
  `Arc::from_raw_addrefed`, which writes the refcount in front of the
  struct. A pointer derived from a reference to the struct may access the
  struct only, so Miri reports the first restyle: Stacked Borrows when
  `Arc::clone` retags outside the reference's range, Tree Borrows when the
  refcount is written through a frozen tag.
- **Change.** `Borrowed` holds an `ArcBorrow<'a, T>`, which keeps the
  provenance of the whole `ArcInner` allocation (`servo-arc-provenance`).
  Servo's `ComputedValuesInner` gains `borrow_<struct>()`, `Arc::borrow_arc`
  of the field, and every `Borrowed` is built from it; `build` calls
  `clone_arc`, so no unsafe code remains there. `mutate`, `take`, `ptr_eq`
  and `Deref` read the struct through `ArcBorrow::get`.
- **Spots.** `style/properties/properties.mako.rs`: the import,
  `borrow_<struct>()` in servo's `ComputedValuesInner`, `StyleStructRef`
  and its methods, and the five places that build `Borrowed`
  (`StyleBuilder::new`, `for_derived_style`, `copy_reset_from`,
  `reset_<struct>_struct`).
- **Fork tests.** None: a style builder needs a device and computed values,
  which the fork's tests do not build. All 14 `stylo` library tests pass.
- **Viper proof.** `miri`: Viper's restyling library tests run under both
  models in its gate; before this patch (and the two below) Stacked Borrows
  and Tree Borrows report undefined behaviour there.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** A generic soundness fix: candidate, draft to the owner
  first. Gecko builds would need `borrow_<struct>()` on Gecko's
  `ComputedValues`, which the fork does not build.

## Patch `stylesheet-contents-arc`

- **Problem.** `CascadeData::collect_applicable_media_query_results_into`
  keeps each effective stylesheet's contents alive in the cascade data
  cache's key: it rebuilt the contents' `Arc` with
  `Arc::from_raw_addrefed(stylesheet.contents(guard))`. That reference
  covers the contents only, so the refcount write is undefined behaviour
  under both models; Miri reports it when Viper's stylist is flushed with
  its user-agent sheets.
- **Change.** A provided method `StylesheetInDocument::contents_arc`
  returns an `ArcBorrow` of the contents. Servo's `Stylesheet` (whose
  contents are a `Locked<Arc<StylesheetContents>>`) answers with
  `Arc::borrow_arc`, and `DocumentStyleSheet` forwards to it; the stylist
  clones that borrow. The default keeps upstream's assumption
  (`ArcBorrow::from_ref` of `contents`) for implementors whose contents
  come from elsewhere, such as Gecko's sheets.
- **Spots.** `style/stylesheets/stylesheet.rs`: the import, the trait
  method, the two servo implementations; `style/stylist.rs`:
  `collect_applicable_media_query_results_into`.
- **Fork tests.** None: the cascade data cache needs a device and a
  stylist. All 14 `stylo` library tests pass.
- **Viper proof.** `miri`, as above.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** A generic soundness fix: candidate, draft to the owner
  first.

## Patch `rule-tree-raw-box`

- **Problem.** The rule tree's nodes live in `UnsafeBox<RuleNode>`, which
  wrapped a `ManuallyDrop<Box<RuleNode>>` and was copied with `ptr::read`
  for every strong and weak reference: several live `Box`es of one
  allocation, each asserting unique access. `RuleNode::push_on_free_list`
  stored `RuleNode::as_mut_ptr()`, a pointer cast from `&RuleNode`, in the
  free list, and `RuleTree::swap_free_list_and_gc` later freed those nodes
  with `Box::from_raw`. Freeing (or writing) through a pointer derived from
  a shared reference is undefined behaviour: Stacked Borrows reports a
  `Unique` retag through a `SharedReadOnly` tag when the tree collects or
  drops its free list, Tree Borrows a write through such a pointer in
  `RuleNode::drop_without_free_list`.
- **Change.** `UnsafeBox` holds a `NonNull<T>` from `Box::into_raw`; `clone`
  copies it, `deref` and `deref_mut` read through it, and `drop` rebuilds
  the `Box` only to drop it. The new `UnsafeBox::as_mut_ptr` returns that
  pointer, with the provenance of the whole allocation, and the free list
  stores it. Size, niche (`Option<StrongRuleNode>` stays one word) and
  auto traits stay those of `Box<T>` (explicit `Send` and `Sync`).
- **Spots.** `style/rule_tree/unsafe_box.rs`: the struct, `Send`/`Sync`,
  `from_box`, `from_raw`, `clone`, the new `as_mut_ptr`, `deref_mut`,
  `drop`, `Deref`; `style/rule_tree/core.rs`: `push_on_free_list` (two
  spots) and the test module.
- **Fork tests.** `rule_tree_raw_box_frees_nodes_through_the_free_list`
  (nodes on the free list, collected and dropped with the tree; under Miri
  it fails on both models without the fix and passes both with it) and
  `rule_tree_raw_box_frees_nodes_after_the_tree` (the path without a free
  list; sound before and after). All 14 `stylo` library tests pass.
- **Viper proof.** `miri`, as above.
- **Commands.** `cargo test -p stylo --lib`;
  `cargo +nightly miri test -p stylo --lib rule_tree_raw_box` with and
  without `MIRIFLAGS=-Zmiri-tree-borrows`.
- **Upstream.** A generic soundness fix: candidate, draft to the owner
  first.

## Patch `has-subtree-iterative`

- **Problem.** For `:has()` with a descendant (or sibling-subtree)
  argument, `matches_relative_selector_subtree` searched the subtree below
  each candidate by calling itself once per tree level. On a document tens
  of thousands of levels deep, `html:has(span)` overflowed the thread's
  stack and aborted the process; Chrome 154 answers such queries. The DOM
  selector APIs' own walks are iterative.
- **Change.** The same pre-order walk (each element, then its subtree, then
  its next sibling), the same selector flags and the same early return,
  with the ancestors whose later siblings remain kept in a
  `SmallVec<[E; 16]>` instead of call frames. The bloom filter that
  `RelativeSelectorFilterMap` builds for a second search of one anchor
  (`add_to_filter`) also recurses per level, but only when the element adds
  hashes to it: Viper's elements add none (`add_element_unique_hashes`
  returns `false` at the first child), so it is not patched.
- **Spots.** `selectors/matching.rs`: `matches_relative_selector_subtree`.
- **Fork tests.** None: the crate's tests have no `Element` implementation.
  All 16 `selectors` tests pass.
- **Viper proof.** `deep_trees_are_walked_without_recursion` (the `api`
  test binary): `:has()` found and not found on a 50,000-deep tree; it
  aborts with a stack overflow without the patch.
- **Commands.** `cargo test -p selectors`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `matches-simple-selector-inline`

- **Problem.** `matches_simple_selector`, the match of one simple selector
  against an element, is called from two loops: `matches_compound_selector`
  (inlined into `matches_complex_selector_internal`, the selector matcher)
  and `matches_compound_selector_from` (called by `TreeStyleInvalidator`,
  Stylo's invalidation). It carries no inlining attribute. While an
  embedder's build reaches only the matcher for an element type, LLVM
  merges the function into that one caller; when the invalidation is
  reachable for the same element type too, the function has two callers,
  is too large for the inliner's threshold and stays out of line, so every
  simple selector of every compound costs a call. In Viper this happened
  when the incremental restyle (V10b part 3) made `TElement::has_snapshot`
  able to return `true`: on a Linux bench host, against Viper's build
  before, `querySelectorAll` of 20 selectors over 10,000 elements ran 3.86%
  more instructions (49,461,589 per round against 47,625,054) and took
  1.034 to 1.037 times as long (80 pairs), and a restyle from scratch of
  10,000 elements with 50 author rules ran 2.85% more (190,421,428 against
  185,139,250) and took 1.033 (1.031–1.035). The control confirms the
  cause: that earlier build, with only this function kept out of line
  (`#[inline(never)]`), runs 4.36% and 2.37% more instructions.
  One codegen unit for the embedding crate does not change it (the two
  callers remain), and neither does `#[inline]`: with the hint the build
  has the same two call sites and runs the same instructions.
- **Change.** `#[inline(always)]` on `matches_simple_selector`. The function
  does not call itself directly (`:is()`, `:where()`, `:not()` and `:has()`
  re-enter the matcher through `matches_complex_selector_list` and
  `match_relative_selectors`, which this patch leaves as they are), so the
  attribute is honoured.
  With it Viper's build has no call site of the function, runs
  46,871,488 instructions per round of the queries (1.58% fewer than the
  earlier build) and 185,170,135 per restyle (0.02% more), and measures
  0.990 to 0.994 for the queries and 1.007 to 1.022 for the restyle over
  40 pairs each in two builds (Stylo taken from a local path, and from a
  local git source as a pinned commit is).
- **Spots.** `selectors/matching.rs`: `matches_simple_selector`.
- **Fork tests.** None: an attribute, with no behaviour to test. All 16
  `selectors` tests pass.
- **Viper proof.** `selector_suite_matches_chrome_goldens` (the
  `selector_goldens` test binary) keeps every result; the effect is a
  paired measurement, recorded in Viper's `viper-style` README, and the
  marker and ledger check fails if a rebase drops the patch.
- **Commands.** `cargo test -p selectors`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `selectors-compound-is-alias`

- **Problem.** Chrome 154's DOM selector APIs accept the legacy
  `:-webkit-any()`: an alias of `:is()` that takes a list of compound
  selectors, where a complex selector, an empty argument or one invalid
  item make the whole selector invalid. `selectors` has `is_is_alias`,
  which parses such an alias as `:is()` itself: a forgiving list of complex
  selectors. Neither Gecko nor Servo has `:-webkit-any()`.
- **Change.** A provided `Parser::parse_compound_is_alias(&self, name)`,
  `false` by default. When it returns `true`, `parse_functional_pseudo_class`
  parses the argument as comma-separated compound selectors
  (`parse_inner_compound_selector`, with the default namespace skipped as
  in `:is()`), none forgiven, and returns one `Component::Is` over them,
  which serializes as `:is(...)`.
- **Spots.** `selectors/parser.rs`: the `Parser` trait,
  `parse_functional_pseudo_class` and the new `parse_compound_is_alias`
  function; the test parser's hook.
- **Fork tests.** `compound_is_alias_takes_a_compound_list` (three
  compounds give one `:is()` of three; inside `:not()`; the name in upper
  case) and `compound_is_alias_refuses_what_is_accepts` (a descendant and a
  child combinator, an empty argument, a trailing comma, an unknown
  pseudo-class, a broken item and a pseudo-element each fail the whole
  selector, while `:is()` still forgives). All 18 `selectors` tests pass.
- **Viper proof.** `compound_is_alias_parses_webkit_any` (`viper-style`'s
  `api` test binary) and the selector goldens `names-webkit-any-*`.
- **Commands.** `cargo test -p selectors`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `chrome-dom-api-pseudos`

- **Problem.** Chrome 154's DOM selector APIs (`querySelector`,
  `querySelectorAll`, `matches`, `closest`) accept pseudo-classes and
  pseudo-elements servo's `SelectorParser` refuses: `:dir()`,
  `:host-context()`, `:horizontal` and 35 more, `::cue`, `::highlight()`,
  `::view-transition-*()`, every `::-webkit-*` name and others (Viper's ADR
  0017, "The selector names Chrome accepts"). Viper's own DOM-API parser
  needs values of servo's `SelectorImpl` for them; servo's enums have no
  variants to hold them.
- **Change.** `NonTSPseudoClass::Dir(Box<str>)` and
  `NonTSPseudoClass::Unmatched(Box<str>)`, appended to the enum: `Dir`
  serializes as `:dir(<ident>)`, `Unmatched` as the serialization it holds,
  and both have empty `state_flag`. The unit `PseudoElement::Unmatched`,
  appended last: `PSEUDO_COUNT` is `Unmatched as usize + 1`, it serializes
  as `::-internal-unmatched`, its `cascade_type` is `Lazy`, and it is the
  one pseudo-element whose `accepts_state_pseudo_classes` is `true` (Chrome
  accepts `::-webkit-scrollbar:hover` and `::cue:hover`). Servo's parser
  builds the three only for an embedder's `SelectorNames`
  (`selector-names-hook`; from V10b-4c1 to STY-FORK-3b the retired
  `chrome-selector-names` built them without a hook); what the
  embedder matches is its own decision (Viper: `:dir()` by directionality, Chrome's
  `:-internal-text-field` on text fields, everything else on nothing).
  From `chrome-after-pseudo-element` (retired) the pseudo-element carried
  an `UnmatchedKind`; since `selector-names-hook` it holds its name, and
  `PSEUDO_COUNT` is its `index()` plus one, written out.
  The payloads are boxed strings, as `Lang`'s, so the enum keeps its size
  (24 bytes on 64-bit targets).
- **Spots.** `style/servo/selector_parser.rs`: the two enums, `PSEUDO_COUNT`,
  both `ToCss` implementations, `impl selectors::parser::PseudoElement`,
  `PseudoElement::cascade_type` and `NonTSPseudoClass::state_flag`. Every
  other match on the two enums in servo code has a wildcard arm.
- **Fork tests.** `chrome_dom_api_pseudos_serialize_with_no_state` (the
  three serializations, empty state, lazy cascade, the state pseudo-class
  rule and the last index) and
  `chrome_dom_api_pseudos_stay_out_of_servo_parsing` (servo's author parser
  still refuses `:dir(ltr)`, `:horizontal`, `::cue`, `::-webkit-scrollbar`
  and `::-internal-unmatched`). All 16 `stylo` library tests pass. The
  second is now `chrome_dom_api_pseudos_internal_name_stays_unparsed`:
  without a hook servo's parser refuses those names and
  `::-internal-unmatched`, as upstream (since STY-FORK-3b; between
  V10b-4c1 and it only `::-internal-unmatched` stayed refused).
- **Viper proof.** `chrome_dom_api_pseudos_parse_and_match_nothing`
  (`viper-style`'s `api` test binary) and the selector goldens `names-*`.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Chrome-specific; not offered.

## Patch `servo-first-line`

- **Problem.** Chrome 154 styles `::first-line`: `getComputedStyle(element,
  '::first-line')` reports its values, and the first formatted line of a
  block takes them. Stylo's servo mode has no such pseudo-element (Servo
  lays out no first line), so its parser refuses `::first-line` and
  `:first-line`, and a stylesheet rule naming one is dropped. Gecko's
  cascade already computes first-line styles and reparents the elements on
  the first line (`FirstLineReparenting`, `Stylist::cascade_style_and_visited`,
  the `APPLIES_TO_FIRST_LINE` flags and the adjuster's
  `IS_IN_FIRST_LINE_SUBTREE`), all in shared code.
- **Change.** `PseudoElement::FirstLine`, an eager pseudo-element placed
  right after `FirstLetter`, so that the eager ones stay first and
  `eager_index()` and `from_eager_index()` keep working; `EAGER_PSEUDO_COUNT`
  is 5, and `cascade_type` returns `Eager` for it, as Gecko cascades it.
  `parse_pseudo_element` accepts `first-line` (the CSS 2 `:first-line`
  reaches it through `selectors::parser::is_css2_pseudo_element`); it
  serializes as `::first-line`; `is_first_line()` is true for it; and
  `property_restriction()` returns `APPLIES_TO_FIRST_LINE`.
  `may_generate_pseudo` keeps its default. In `data.rs` the empty eager
  array is `[const { None }; EAGER_PSEUDO_COUNT]` instead of a literal of
  four `None`s, which no longer has the array's length in servo builds
  (Gecko's count stays four). In `properties/data.py`, servo builds add
  `visibility` to the first-line properties: Blink 154 marks it
  `valid_for_first_line` (`third_party/blink/renderer/core/css/css_properties.json5`),
  and it is the one difference between that list and Stylo's among the 51
  properties Viper reports. Other differences outside those 51 (Chrome
  also lists `box-shadow` and `text-justify`; Stylo also lists SVG text
  properties and some font and text properties under other names) are
  left as they are.
- **Spots.** `style/servo/selector_parser.rs`: the enum, `ToCss`,
  `EAGER_PSEUDO_COUNT`, `is_first_line`, `cascade_type`,
  `property_restriction` and `parse_pseudo_element`; `style/data.rs`:
  `EMPTY_PSEUDO_ARRAY`; `style/properties/data.py`:
  `PropertyRestrictions.first_line`.
- **Fork tests.** `servo_first_line_parses_serializes_and_restricts`: the
  two spellings in any case parse in author selectors and
  `p::first-line::before` does not; the serialization; `is_first_line`,
  eagerness and the eager index round trip, the last eager pseudo-element;
  the restriction, which `color` and `visibility` pass and `margin-top` and
  `display` do not. All 17 `stylo` library tests pass.
- **Viper proof.** `servo_first_line_parses_and_restricts`
  (`viper-style`'s `api` test binary), and the computed-value golden
  fixture `first-line.html`: all 51 cases equal Chrome 154, after a full
  restyle and after incremental ones.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Candidate; draft to the owner first. Nothing sent.

## Patch `stack-limit-miri`

- **Problem.** `StackLimitChecker` (`style/context.rs`) is made with every
  `ThreadLocalStyleContext` and records the address of a local variable
  less the allowed stack size. `limit_exceeded`, which the invalidation
  calls before it descends (`TreeStyleInvalidator`,
  `style/invalidation/element/invalidator.rs`), compares a later local's
  address with it, and in debug builds first checks that the distance to
  the stack's bottom stays within `STYLE_THREAD_STACK_SIZE_KB` plus 10 KiB.
  That assumes one contiguous stack that grows downwards. Miri does not
  model one: each local is a separate allocation at an address of Miri's
  allocator, so the distance means nothing and grows with what was
  allocated since the checker was made. Viper's slow Miri run of
  2026-10-16 failed two incremental-restyle tests on it (`assertion failed:
  distance_to_stack_bottom <= max_allowable_distance` at
  `style/context.rs:582`), with no undefined behaviour and no leak; `new`'s
  subtraction can also overflow when Miri's address is below the limit.
  Real builds are unaffected: their stacks are contiguous.
- **Change.** Under `cfg(miri)` only (`cfg!(miri)`, which is `false`
  outside Miri), `limit_exceeded` returns `false` before its checks, so the
  invalidation recurses as it does on a real stack well within its limit,
  and `new` takes `saturating_sub`. Builds outside Miri run upstream's
  code; nothing else in either function changes. Neither of the other ways
  works: `SERVO_STYLE_THREAD_STACK_SIZE_KB` moves the threshold, and `new`
  then subtracts a larger limit from Miri's address; turning Stylo's debug
  assertions off under Miri hides every other assertion.
- **Spots.** `style/context.rs`: `StackLimitChecker::new` and
  `StackLimitChecker::limit_exceeded`.
- **Fork tests.** None: the checker is reached by an invalidation under
  Miri. All 17 `stylo` library tests pass.
- **Viper proof.** `miri`: Viper's slow Miri run (`miri_slow_all` in its
  `scripts/gate/miri.sh`) requires the two tests by name,
  `incremental::a_mixed_case_attribute_restyles_what_lowercase_selectors_read`
  and `incremental::display_none_subtrees_follow_changes_anywhere`, under
  Stacked Borrows and Tree Borrows; without the patch both fail on the
  assertion.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** A candidate for test tooling; draft to the owner first.

## Patch `chrome-layout-properties`

- **Problem.** Servo builds parse `contain`, `backdrop-filter` and
  `offset-path` only behind `layout.unimplemented`, and build
  `content-visibility` and `transform-box` for Gecko only, refusing
  `transform-box`'s `content-box` and `stroke-box`; Chrome 154 parses all
  of them, and `will-change` keeps their names. A stylesheet's
  declarations of them were dropped.
- **Change.** The two preference gates and the two Gecko-only engines go;
  `content-visibility`'s `Animate`, `ComputeSquaredDistance` and
  `ToAnimatedZero` impls, which the generated animation code needs, are
  built for servo too; servo's `all_transform_boxes_are_enabled` answers
  `true`. `container-type` and `container-name` follow from `chrome-prefs`.
  Viper's decision rule: with the patch, its layout corpus (development
  split) loses no value and its `contain` test meets Chrome's values (a
  contained float's box 50px tall, the next block at y 58), so every
  property landed.
- **Spots.** `style/properties/longhands.toml` (five properties),
  `style/properties/helpers/animated_properties.mako.rs` (the import and
  three impls), `style/values/specified/transform.rs`
  (`all_transform_boxes_are_enabled`) and `style/values/specified/box.rs`
  (the test module).
- **Fork tests.** `chrome_layout_properties_parse_in_servo_builds`; all 20
  `stylo` library tests pass.
- **Viper proofs.** `chrome_layout_properties_parse_and_compute` in the
  gate's patch proofs, and viper-layout's
  `contained_floats_stay_inside_their_box`.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Chrome-specific, so not offered.

## Patch `selectors-after-pseudo-element-hook`

- **Problem.** Selectors 4 section 3.6.3 lets each pseudo-element's
  specification allow pseudo-classes after it beyond the user actions
  (`:only-child` after the view-transition parts, CSS View Transitions 1),
  and an embedder may take names after a pseudo-element that it refuses on
  elements. Upstream fixes the rule in the parsing state: only a
  user-action pseudo-class, and only after a pseudo-element that accepts
  state pseudo-classes (tree-structural ones only in a pseudo-element
  tree), so a parser cannot decide it per pseudo-element.
- **Change.** The parsing state `CHECK_AFTER_PSEUDO_ELEMENT`, set after a
  pseudo-element that is not element-backed (and not after `::slotted()`),
  under which the pseudo-classes that follow it, and those inside its
  `:is()`, `:where()` and `:not()`, parse without upstream's checks; the
  compound then hands each simple selector to the `Parser` hook
  `valid_after_pseudo_element` (`check_after_pseudo_element`, which
  forgives an invalid item of `:is()` or `:where()` as written and fails a
  `:not()` with one). The hook's default is upstream's rule, so upstream's
  tests and every other `Parser` are unchanged. An `:is()` alias
  (`selectors-compound-is-alias`) is refused after such a pseudo-element,
  as upstream refuses a functional pseudo-class there. A second hook,
  `parse_non_ts_pseudo_class_after_pseudo_element` (by default
  `parse_non_ts_pseudo_class`), lets a parser take a name there that it
  refuses elsewhere. The hooks are on `Parser`, not on the `PseudoElement`
  trait, which has no `SelectorImpl` to name the pseudo-classes. Servo's
  `SelectorParser` answers the first through `selector-names-hook`: the
  embedder's `valid_after`, and without a hook or an answer upstream's
  rule.
- **History.** Added by Viper's V10b-4c2 as the `selectors` half of
  `chrome-after-pseudo-element`, whose `stylo` half (a fixed table in
  `servo/chrome_after.rs`) Viper's STY-FORK-3b retired; the hooks and their
  tests are unchanged, under this id.
- **Spots.** `selectors/parser.rs`: the state flag and the three
  `SelectorParsingState` checks, the two `Parser` hooks, the compound loop,
  `check_after_pseudo_element` and `valid_after`, the refusals of a
  functional pseudo-class and of a non-user-action one, the alias refusal,
  and the test parser's switch.
- **Fork tests.** `after_pseudo_element_default_keeps_upstream_rule` and
  `after_pseudo_element_parses_its_own_names` (`selectors`; every input of
  the first but `::before:-webkit-any(:hover)`, the test parser's alias,
  gives the same result on the parser before the patch);
  `selector_names_hook_decides_what_follows_a_pseudo_element` and
  `selector_names_hook_absent_gives_upstream_answers` (`stylo`, through
  servo's parser).
- **Viper proof.** `selector_names_hook_in_stylesheets_and_queries`:
  Basic's `valid_after` decides what follows a pseudo-element in its
  sheets and its DOM selector APIs alike.
- **Commands.** `cargo test -p selectors`, `cargo test -p stylo --features
  servo --lib`.
- **Upstream.** Generic; a candidate, drafted to the owner first.

## Patch `servo-display-contents-unboxing`

- **Problem.** CSS Display 3 Appendix B makes `display: contents` compute
  to `display: none` on the elements whose rendering is not their
  children's boxes: br, wbr, meter, progress, canvas, embed, object, audio,
  iframe, img, video, frame, frameset, input, textarea and select; on an
  `svg` element whose parent is not an SVG element; on SVG elements other
  than a nested `svg`, `a`, `g`, `use`, `tspan` and `textPath`; and on
  MathML elements. Chrome 154 reports `none` there (Viper's computed-value
  golden `display-contents-unboxing-display`: every HTML element of the
  list, the top-level `svg`, a `rect`, `math` and `mi`; `button`,
  `details`, `fieldset`, `legend`, a nested `svg` and a `g` keep
  `contents`). Stylo has the rule, `is_effective_display_none_for_display_contents`
  and the element half of `adjust_for_prohibited_display_contents`, in
  Gecko builds only, so servo builds reported `contents`.
- **Change.** Both functions and `is_topmost_svg_svg_element` are built in
  servo builds too, and `adjust` calls the adjustment in both. Servo's
  atom set has none of the element names, so a small `element_name!`
  macro takes them from `atom!` in Gecko builds and from the local names
  (`local_name!`) in servo builds. The pseudo-element branch, which turns
  `display: contents` on `::before` and `::after` into `inline`, stays
  Gecko-only: servo builds leave a pseudo-element's `contents` alone, as
  before, and no Viper golden shows Chrome changing it. Frames and
  framesets then compute `block` (`chrome-frames-and-textarea`).
- **Spots.** `style/style_adjuster.rs`: the element-name type and macro,
  `is_topmost_svg_svg_element`, `is_effective_display_none_for_display_contents`,
  `adjust_for_prohibited_display_contents` and its call in `adjust`.
- **Fork tests.** None: the adjustment needs an element and a style
  context, which the fork's tests do not build. All 27 `stylo` library
  tests pass.
- **Viper proofs.** `servo_display_contents_unboxing` (the cascade test
  binary) and the computed-value fixture `display-contents-unboxing.html`;
  `viper-layout` reads the computed `display` for these elements since.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Candidate (it is the specification's rule); draft to the
  owner first.

## Patch `chrome-frames-and-textarea`

- **Problem.** Chrome 154 computes `display: block`, `position: static`
  and `float: none` for every HTML `frame` and `frameset` element, whatever
  the author asks (`display: none` and `contents` included; both elements
  always have a box), and computes a `textarea`'s `overflow-x` and
  `overflow-y` of `visible` as `auto` (Viper's computed-value goldens
  `frameset-display-display`, `-position`, `-float` and
  `overflow-controls-overflow-x`, `-y`). Upstream has neither rule.
- **Change.** In servo builds, a new adjustment right after the Appendix B
  one: for an HTML `frame` or `frameset` (not a pseudo-element) it sets the
  three values; for an HTML `textarea` it turns each `visible` axis into
  `auto`, before `adjust_for_overflow` reconciles the two axes.
- **Spots.** `style/style_adjuster.rs`: `adjust_for_frames_and_textarea`
  and its call in `adjust`.
- **Fork tests.** None, for the reason above. All 27 `stylo` library
  tests pass.
- **Viper proofs.** `chrome_frames_and_textarea` (the cascade test binary),
  the computed-value fixtures `frameset-display.html` and
  `overflow-controls.html`, and `viper-layout`'s frameset boxes
  (`framesets_lay_out_their_frames_as_chrome`).
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Chrome-specific, so not offered.

## Patch `line-height-whole-percent`

- **Problem.** Chrome 154 computes a percentage `line-height` from the
  percentage truncated toward zero to a whole percent: `130.5%` of 20px is
  26px, `99.9%` of 13px is 12.87px, `0.5%` is 0px (Viper's computed-value
  golden `line-height-percent-line-height`, four font sizes). Stylo
  computes the exact percentage (26.1px, 12.987px, 0.05px).
- **Change.** In servo builds the percentage arm of
  `LineHeight::to_computed_value` multiplies the font size by the whole
  percent and divides by 100 once, in `f64`, so a whole `130%` of 20px is
  exactly 26px (`1.3_f32 * 20.0` is not). The parser keeps the percentage
  as its number over 100 in `f32`, so `whole_percent` first recovers the
  number as written from the fraction's shortest decimal (`1.3_f32 *
  100.0` is not exactly 130), then truncates it.
- **Spots.** `style/values/specified/font.rs`: `whole_percent`,
  `whole_percent_line_height`, the percentage arm, the test module.
- **Fork tests.** `line_height_whole_percent_truncates_the_number_as_written`;
  all 27 `stylo` library tests pass.
- **Viper proofs.** `line_height_whole_percent` (the cascade test binary,
  worked by hand) and the computed-value fixture `line-height-percent.html`.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Chrome-specific, so not offered.

## Patch `line-height-calc-layout-unit`

- **Problem.** Chrome 154 resolves a line-height `calc()` that mixes a
  percentage and a length in its layout unit, 1/64 px: the percentage is of
  the font size truncated to 1/64 px, and the result is truncated to
  1/64 px (`calc(130.5% + 0px)` of 10px is 13.046875px, reported as
  13.0469px; `calc(1000% + 0px)` of 10.99px is 109.84375px, not 109.890625px).
  A `calc()` of lengths only is that length (`calc(13.05px + 0px)` is
  13.05px) and one of percentages only is that percentage
  (`calc(50% + 50%)` of 10.99px is 10.99px) (Viper's computed-value
  goldens `line-height-calc-line-height` and
  `line-height-percent-line-height`). Stylo computes every `calc()`
  exactly.
- **Change.** In servo builds the `calc()` arm reads the specified
  expression's leaves (its computed form drops a `+ 0px`, which Chrome
  keeps): lengths only give the computed length, percentages only go
  through `line-height-whole-percent`'s rule, and a mix is resolved against
  the font size truncated to 1/64 px and truncated to 1/64 px
  (`layout_unit`).
- **Spots.** `style/values/specified/font.rs`: `layout_unit`, the `calc()`
  arm, the test module.
- **Fork tests.** `line_height_calc_layout_unit_truncates_to_64ths`; all 27
  `stylo` library tests pass.
- **Viper proofs.** `line_height_calc_layout_unit` (the cascade test
  binary, worked by hand) and the computed-value fixture
  `line-height-calc.html`.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Chrome-specific, so not offered.

## Patch `stylesheet-parse-options`

- **Problem.** What Stylo's parsers accept is fixed by the build and by
  global preferences: an embedder cannot parse one document's style sheets
  at one CSS level and another's at another, nor decide a choice per parse.
  Viper needs that for the `s` attribute flag ([Selectors 4 section
  6.3](https://drafts.csswg.org/selectors-4/#attribute-case)): its Basic
  dialect accepts the flag, its legacy dialect refuses it, and both style
  documents in one process. The earlier patch `chrome-attr-s-flag` made
  servo's `SelectorParser` refuse the flag for every sheet.
- **Change.** A new type `style::stylesheets::ParseOptions`
  (`#[non_exhaustive]`; `Default` is upstream's behaviour; built as
  `ParseOptions::default()` with fields set after) is a public field of
  `ParserContext`, which `ParserContext::new` sets to the default, and of
  `SelectorParser`. Every `SelectorParser` built from a context (style
  rules and nested rules, `@supports selector()`, `@scope`) copies the
  context's options; the context-free `parse_author_origin_no_namespace`
  uses the default. `StylesheetContents::from_str_with_options`,
  `Stylesheet::from_str_with_options` and
  `parse_style_attribute_with_options` take the options; the forms without
  `_with_options` pass the default, so their behaviour is unchanged. The
  first field, `attribute_s_flag` (default `true`), is servo's answer to
  `selectors-attr-flag-hook`'s `parse_case_sensitive_attribute_flag`: when
  `false`, a selector using the flag is invalid, so a style rule whose
  selector list holds it is dropped and a forgiving list drops just that
  selector. Declaration blocks hold no selector, so the field changes
  nothing in a style attribute; its `_with_options` form is there for
  later fields. Not covered: the CSSOM's rule insertion and the other
  entry points parse with the default.
- **Spots.** `style/stylesheets/parse_options.rs` (new: the type and the
  test module), `style/stylesheets/mod.rs` (module and export),
  `style/parser.rs` (the field and its default), `style/selector_parser.rs`
  (the field; `parse_author_origin_no_namespace`),
  `style/servo/selector_parser.rs` (the hook, which replaces
  `chrome-attr-s-flag`'s, and that patch's test module removed),
  `style/stylesheets/stylesheet.rs` (the two `from_str_with_options` and
  `parse_rules`), `style/properties/declaration_block.rs`
  (`parse_style_attribute_with_options`), `style/stylesheets/rule_parser.rs`,
  `supports_rule.rs` and `scope_rule.rs` (the options copied), and, until
  STY-FORK-3b removed those files, the test-only struct literals in
  `style/servo/chrome_names.rs` and `chrome_after.rs` (the default).
- **Fork tests.** `stylesheet_parse_options_default_accepts_the_s_flag`,
  `stylesheet_parse_options_refuse_the_s_flag` and
  `stylesheet_parse_options_style_attribute`; all 29 `stylo` library
  tests and the 20 `selectors` tests pass.
- **Viper proof.** `stylesheet_parse_options_decide_the_s_flag` (the
  cascade test binary): the legacy dialect refuses the flag in a
  stylesheet, the Basic dialect accepts it.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Generic (no default changes), so a candidate; a draft goes
  to the Viper owner first, and nothing is sent without the owner's
  go-ahead.

## Patch `value-grammar-options`

- **Problem.** Servo builds parse some standard grammars only for Gecko or
  behind `layout.unimplemented`, and an embedder had no way to give one
  document extra spellings or refusals and another the standards'
  answers.
- **Change.** `ParseOptions` (from `stylesheet-parse-options`) gains two
  lists, empty by default, so the default is the grammars:
  `value_aliases: &'static [(&'static str, &'static str, &'static str)]`,
  `(property, spelling, keyword)`, and
  `refused_values: &'static [(&'static str, &'static str)]`,
  `(property, keyword or function)`, and a third,
  `unsupported_values` (the same shape), which only a supports condition
  reads (`Declaration::eval`, so `@supports` and `CSS.supports`: CSS
  Conditional 3 section 6.1's values without a usable level of support).
  `PropertyDeclaration::parse_into`
  first asks `ParseOptions::rewrite_value` about the declared property's
  name (shorthand or longhand as declared, no expansion to sub-properties):
  when a list names it, the value's tokens are walked at every nesting
  depth; a listed identifier or function name refuses the declaration
  (an unquoted `url(…)`, one token in CSS Syntax 3 section 4.3.6, names
  the function `url` as its quoted spelling does, since STY-FORK-URL-1),
  and each whole identifier equal to a listed spelling is replaced by its
  keyword, and the rewritten text is parsed instead. Both compare ASCII
  case-insensitively and apply in every origin; refusals are matched on
  the value as written. The grammar enablements carry no option:
  `text-decoration-line`'s Gecko keyword list in servo builds,
  `TextIndent::parse` without its servo early stop, `counter-reset` and
  `counter-increment` without `layout.unimplemented`, `counter-set`,
  `text-wrap-style` (with `pretty`, servo builds) and the `text-wrap`
  shorthand. `chrome-value-parsing`'s derive aliases and spellings
  (`TextAlignKeyword`, `TextAlign::MatchParent`, `CursorKind`,
  `FontSizeKeyword`, `unicode-bidi`'s `servo_aliases`) and its refusals
  (`TextTransform::validate_mixed_flags`, `reversed()`, `symbols()`) are
  gone: those files equal upstream's again. Not covered: a value holding
  `var()` is substituted later with the default options.
- **Spots.** `style/stylesheets/parse_options.rs` (the fields,
  `rewrite_value`, `unsupported` and the test module),
  `style/stylesheets/supports_rule.rs` (`Declaration::eval`),
  `style/stylesheets/mod.rs` (the
  crate export), `style/properties/mod.rs` (`parse_into`, and upstream's
  body as `parse_value_into`), `style/values/specified/text.rs`
  (`TextDecorationLine`, `TextIndent::parse`),
  `style/properties/longhands.toml` (the three counter properties,
  `text-wrap-style`), `style/properties/shorthands.toml` and
  `style/properties/shorthands.rs` (`text-wrap`), and the import of
  `chrome-layout-properties`' test in `style/values/specified/box.rs`,
  whose helper this module's tests now hold.
- **Fork tests.** `value_grammar_options_default_parses_the_grammars`,
  `value_grammar_options_alias_whole_identifiers`,
  `value_grammar_options_refuse_names_at_any_depth`,
  `value_grammar_options_refuse_unsupported_values_in_supports_only` and
  `value_grammar_options_refuse_url_in_both_spellings`.
- **Viper proofs.** `value_grammar_basic_answers` (Viper's Basic lists) and
  `value_grammar_options_take_a_test_list` (a test list through the
  options), in the gate's patch proofs.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** The options are generic, so a candidate; the grammar
  enablements are upstream's own grammars. A draft goes to the Viper owner
  first, and nothing is sent without the owner's go-ahead.

## Patch `servo-scripting-media-feature`

- **Problem.** Upstream's servo media feature list lacks Media Queries 5
  section 9.1's `scripting` feature, so `(scripting)` was an unknown
  feature (Gecko's evaluator asks its document).
- **Change.** A `Scripting` keyword (`none`, `initial-only`, `enabled`) and
  a `scripting` feature that always evaluates to `enabled`, because the
  embedder runs scripts (Viper's S3-SCRIPTING-OFF may add a device flag
  for documents whose scripts are off), with its atom. Split from
  `chrome-value-parsing` unchanged.
- **Spots.** `style/servo/media_features.rs` (the feature and its test
  module) and `stylo_atoms/static_atoms.txt` (the atom).
- **Fork tests.** `servo_scripting_media_feature_parses`.
- **Viper proof.** `servo_scripting_media_feature_is_enabled`.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `to-arc-provenance`

- **Problem.** `ContainerCondition`'s container lookup turned the
  container's style into an `Arc` with `ComputedValues::to_arc`, which
  calls `Arc::from_raw_addrefed(self)` on `&self`. That reference covers
  the values only, not the reference count in front of them: the fault
  `style-struct-arc-borrow` and `stylesheet-contents-arc` fix elsewhere,
  undefined behaviour under both of Miri's aliasing models. Servo builds
  reach it as soon as they parse `@container` (`servo-container-queries`).
- **Change.** `ContainerLookupResult` gains a lifetime and holds a
  `ContainerStyle`: `Borrowed` for the style the caller passed down (an
  originating element's, while a pseudo-element is matched) and `Shared`
  for a clone of the element data's primary `Arc`; it dereferences to
  `ComputedValues`. `Context::for_container_query_evaluation` borrows the
  style instead of taking an `Arc`, as it only ever read it. Servo builds
  drop `ComputedValues::to_arc`; Gecko's (`gecko.mako.rs`) is unchanged.
- **Spots.** `style/stylesheets/container_rule.rs` (`ContainerStyle`,
  `traverse_container`, `valid_container_info`, `find_container`,
  `matches`), `style/values/computed/mod.rs`
  (`for_container_query_evaluation`) and
  `style/properties/properties.mako.rs` (servo's `to_arc`).
- **Fork tests.** None: a container lookup needs a `TElement` with element
  data and a stylist, which the fork's tests do not build. All `stylo`
  library tests pass.
- **Viper proof.** `a_container_query_matches_under_miri` styles a
  document whose rules match through both lookups (an element's, and a
  `::before`'s through its originating element's style). The gate runs it as
  a named proof; Miri runs it under Stacked Borrows and Tree Borrows in the
  nightly slow run (`--test api`), and Viper's PR recorded both runs.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** A generic soundness fix: candidate, draft to the owner
  first.

## Patch `servo-container-queries`

- **Problem.** Upstream parses `@container` rules
  (`stylesheets/rule_parser.rs`) and the container relative lengths
  `cqw`, `cqh`, `cqi`, `cqb`, `cqmin` and `cqmax`
  (`values/specified/length.rs`) in Gecko builds only, builds the
  `container` shorthand for Gecko only, and leaves `style()` queries and
  `container-type` and `container-name` off in servo's preferences. CSS
  Conditional 5 defines all of them (sections 5.2 to 5.4, 6.2 and 7).
  Upstream also flags a style that read a `style()` query or a container
  unit, but not one that read a size or name-only query, so an embedder
  cannot tell which styles a container's size may change.
- **Change.** The two `cfg!(feature = "gecko")` guards go; the shorthand
  is built in servo builds behind `layout.container-queries.enabled`, the
  preference of its longhands; `layout.container-queries.enabled` (from
  `chrome-prefs`) and `layout.css.style-queries.enabled` are true. The
  rules take part in servo's cascade, rule tree and invalidation through
  the code Gecko builds already use. `ComputedValueFlags` gains
  `DEPENDS_ON_CONTAINER_QUERY` (bit 28), a cascade input that
  `ContainerCondition::matches` sets for every condition it evaluates.
  Units in `@page` stay refused, as in Gecko builds.
- **Spots.** `style/stylesheets/rule_parser.rs`,
  `style/values/specified/length.rs`, `style/stylesheets/container_rule.rs`
  (`matches`, and the test module),
  `style/properties/computed_value_flags.rs`,
  `style/properties/shorthands.toml`, `style/properties/shorthands.rs`,
  `stylo_static_prefs/preferences.toml` and `stylo_static_prefs/src/lib.rs`.
- **Fork tests.** `servo_container_queries_parse_container_rules` (the
  preludes and their serialization, invalid preludes dropped,
  `<general-enclosed>` kept), `servo_container_queries_parse_container_units`,
  `servo_container_queries_parse_the_container_shorthand` and
  `test_basic_preferences`.
- **Viper proof.** `servo_container_queries_evaluate`; Viper's own parse
  suite and cascade tests hold the rest (V10b-10a).
- **Commands.** `cargo test -p stylo --lib`, `cargo test -p
  stylo_static_prefs`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `container-size-px`

- **Problem.** `TElement::query_container_size` answered in app units
  (1/60 px). An embedder whose layout measures in finer units (1/64 px,
  say) loses the size's exact value: a 333.328125 px container reads
  333.333 px, so `(width < 333.33px)` fails and `100cqw` computes the
  wrong length.
- **Change.** The trait method answers
  `Size2D<Option<CSSPixelLength>>`; `ContainerInfo` and
  `ContainerSizeQueryResult` keep CSS px, the size features read them
  directly, `cqmin` and `cqmax` compare them with `min` and `max`, and the
  small-viewport fallback converts its app units to px.
  `Orientation::eval` is generic over the unit, so media and container
  queries share it. Gecko's implementation converts its app units, which
  is exact.
- **Spots.** `style/dom.rs`, `style/stylesheets/container_rule.rs`,
  `style/values/specified/length.rs`, `style/queries/values.rs` and
  `style/gecko/wrapper.rs` (not built by Viper).
- **Fork tests.** `container_size_px_keeps_sizes_exact`.
- **Viper proof.** `container_size_px_compares_exactly`.
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Generic; a candidate, drafted to the owner first.

## Patch `line-height-number-f64`

- **Problem.** CSS Inline 3 section 5.1 makes a unitless `line-height`'s
  used value the number times the element's font size. Upstream keeps the
  computed number in `f32` and folds a `calc()` of numbers in `f32`, so
  `calc(20 / 12)` of 12px is a little under 20px, and a layout that
  truncates to a fixed-point unit (1/64 px) loses a unit there; so does a
  plain number with more digits than `f32` holds (`1.66666667` of 12px).
- **Change.** In servo builds the computed number is `LineHeightNumber`,
  an `f64`. The specified number keeps the parsed number (its
  serialization and `f32` computation are unchanged) and the number as
  written in `f64`: the number token's text, or a math function of
  number tokens combined by `+`, `-`, `*`, `/`, parentheses and nested
  `calc()`, evaluated in `f64` (CSS Values 4 section 10.1; section 5
  leaves a number's precision to the implementation). Any other math
  function (percentages, other functions, constants) and a result that
  `f64` does not round to the `f32` value (one clamped by range checking,
  section 10.12, or an infinite one) keep the `f32` value. The resolved value and the `lh`
  unit multiply the `f64` number by the font size in `f64`, rounded once
  to `f32`. The specified value is larger, so the `line-height`
  declaration is boxed (`longhands.toml`, and the `font` shorthand boxes
  its longhand). Other builds keep the `f32` computed number.
- **Spots.** `style/values/specified/font.rs` (`LineHeightNumber`,
  `exact_number` and its parser, `parse_line_height_number`,
  `to_computed_value`, `from_computed_value`, the test module),
  `style/values/computed/font.rs` (the computed type and the resolved
  value), `style/device/servo.rs` (`calc_line_height`),
  `style/properties/longhands.toml` and `style/properties/shorthands.rs`.
- **Fork tests.** `line_height_number_f64_reads_numbers_as_written`,
  `line_height_number_f64_computes_the_number_as_written`.
- **Viper proof.** `line_height_number_f64`; Viper's layout multiplies
  the number in `f64` (its ADR 0024).
- **Commands.** `cargo test -p stylo --lib`.
- **Upstream.** Generic; a candidate, drafted to the owner first.

## Patch `selector-names-hook`

- **Problem.** Which pseudo-class and pseudo-element names a sheet
  accepts, with which arguments, and what may follow a pseudo-element, is
  fixed in servo's parser: upstream's names and rule (until Viper's
  STY-FORK-3b, this branch's default tables). An embedder whose DOM
  selector APIs follow a table of its own cannot make its stylesheets
  agree with them.
- **Change.** `ParseOptions::selector_names` holds an embedder's
  `SelectorNames` (`stylesheets/parse_options.rs`, exported from
  `stylesheets`), default `None`. When it is set, servo's `SelectorParser`
  first refuses, outside user-agent sheets, every name the hook's
  `refuses` names, then asks `pseudo_class` or `pseudo_element` (with
  itself, the enclosing parser, and the arguments of a functional name),
  then parses servo's own names;
  `valid_after_pseudo_element` takes the hook's `valid_after`, and without
  an answer upstream's rule (a user-action pseudo-class after a
  pseudo-element that accepts state pseudo-classes);
  `parse_compound_is_alias` takes the hook's `compound_is_alias`. An
  embedder parses the selectors nested in arguments, such as a compound
  selector, with the parser it is given, so they keep its declared
  namespaces, origin, supports-condition mode and options (the hook
  included), as the enclosing selector does. Without a hook servo's
  parser gives upstream's answers: its own names (`:lang()` takes a
  string), none beyond them, and upstream's rule after a pseudo-element;
  until STY-FORK-3b this branch's default tables answered then.
  `PseudoElement::Unmatched` holds its name, so `PseudoElement` is no
  longer `Copy` (two clones in `matching.rs`, one in
  `ComputedValues::pseudo`), `index()` and `from_eager_index` match the
  variants instead of `as usize` and a transmute, and servo's
  `ComputedValues` is 248 bytes.
- **Spots.** `style/stylesheets/parse_options.rs` (the field, the trait,
  `PartialEq` by hook identity and `Debug` by hand, the test module),
  `style/stylesheets/mod.rs`, `style/servo/selector_parser.rs` (the
  variant, `PSEUDO_COUNT`, `index`, `from_eager_index`, `embedder_name`
  and the five `Parser` methods), `style/matching.rs`,
  `style/properties/properties.mako.rs`.
- **Fork tests.** `selector_names_hook_decides_the_names`,
  `selector_names_hook_refuses_outside_user_agent_sheets`,
  `selector_names_hook_decides_what_follows_a_pseudo_element`,
  `selector_names_hook_in_stylesheets` (`:lang()` takes a string again
  under a hook; distinct zero-sized hooks compare unequal),
  `selector_names_hook_nests_with_the_enclosing_parser` (the test hook's
  `:host-context()` keeps a declared `svg` namespace in `svg|a` and refuses
  an unknown name in `:is()` in a supports condition; without a hook
  servo's parser has no `:host-context()`),
  `selector_names_hook_absent_gives_upstream_answers` (without a hook, in
  every origin: none of the names the retired tables took, every servo
  name they refused, nothing after `::before`) and
  `selector_names_hook_indices_stay_distinct`, with two test
  implementations.
- **Viper proof.** `selector_names_hook_in_stylesheets_and_queries`:
  Viper's Basic names in its sheets and its DOM selector APIs alike.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic; a candidate, drafted to the owner first.

## Patch `percentage-number-f64`

- **Problem.** CSS Values 4 section 5.1.3 defines a `<percentage>` by
  the number written. Upstream keeps a percentage as that number divided
  by 100 in `f32`, so a number with more significant digits than `f32`
  holds cannot be recovered from it: `66.666667%` is the fraction
  `0.6666667`, which reads back as `66.66667`, where the number written,
  rounded to `f32`, is `66.666664`. A layout that resolves a percentage as
  the number written times its basis over 100 (777px of it is 518px from
  the read-back number and 517.984375px from the written one, in a
  1/64 px unit) cannot get the second.
- **Change.** In servo builds `NoCalcPercentage` keeps its fraction as a
  `PercentageFraction`, an `f64` (other builds keep upstream's `f32`,
  which their C layout needs). `LengthPercentage`'s parser reads the
  percentage token's text (after the whitespace and comments `next`
  skips) and keeps its number over 100 in `f64` when that rounds to the
  token's `unit_value`, else the `unit_value` (`from_token`); every other
  constructor widens its `f32`. `get` rounds to `f32`, so every value
  servo computes, serializes and reifies is unchanged. The computed
  `LengthPercentage`'s inline number is a `PercentageFraction` too
  (lengths keep their `f32`, widened): `new_percent_fraction` keeps the
  specified fraction when it rounds to the computed percentage (so a
  clamped or normalized value keeps its own), and
  `to_percentage_fraction` returns it. `Clone`, `map_lengths` and a
  positive percentage's `clamp_to_non_negative` keep the fraction, and
  `PartialEq` compares inline numbers as kept. A percentage computed
  otherwise (a `calc()`, an interpolation, `from_computed_value`) keeps
  its `f32`. The computed `LengthPercentage` grows from 8 to 16 bytes in
  64-bit servo builds, and with it the style structs that hold one (the
  `Position` struct from 448 to 568 bytes, `Margin` from 72 to 104,
  `Padding` from 32 to 64, `Border` from 392 to 488).
- **Spots.** `style/values/specified/percentage.rs`
  (`PercentageFraction`, `NoCalcPercentage`, `from_token`, `fraction`,
  `get`, the conversions, the test module), `style/values/specified/length.rs`
  (`LengthPercentage::parse_internal`), `style/values/computed/length_percentage.rs`
  (the type, `new_length`, `new_percent`, `new_percent_fraction`,
  `to_percentage_fraction`, `unpack`, `unpack_mut`, `map_lengths`,
  `clamp_to_non_negative`, `PartialEq`, `Clone` and the specified value's
  `to_computed_value`).
- **Fork tests.** `percentage_number_f64_keeps_the_number_written`,
  `percentage_number_f64_computes_the_number_written`.
- **Viper proof.** `percentage_number_f64`; Viper's layout resolves the
  number written (its ADR 0023).
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic; a candidate, drafted to the owner first.

## Patch `servo-device-media-features`

- **Problem.** Upstream's servo media feature list lacks Media Queries 5's
  `color-gamut` (section 6.4), `dynamic-range` (6.5),
  `prefers-reduced-motion` (12.1), `prefers-contrast` (12.3) and
  `forced-colors` (12.4), so a query on one parses as `<general-enclosed>`
  and is unknown: neither `(prefers-reduced-motion: no-preference)` nor its
  negation matches. Servo's `Device::forced_colors` is fixed at `none`
  (upstream's gecko build reads its document).
- **Change.** The four keyword types (`ColorGamut` and `DynamicRange`
  ordered from the narrowest, `PrefersReducedMotion`, `PrefersContrast`;
  `forced-colors` keeps the shared `ForcedColors`) and
  `DeviceMediaFeatures`, the embedder's five settings, whose default is
  `srgb`, `standard`, `no-preference`, `no-preference` and `none`. The
  servo `Device` keeps one (`set_device_media_features`,
  `device_media_features`), and `forced_colors` returns its setting, so
  `active` also makes the cascade ignore author colors, as CSS Color
  Adjustment 1 section 3 asks and upstream's gecko build already does. The five
  features join the servo list with their atoms. A gamut or range matches
  every value up to the device's; in a boolean context every gamut and
  range matches, and `no-preference` and `none` do not (Media Queries 5's
  boolean-context rule). `Device::new` keeps its signature.
- **Spots.** `style/servo/media_features.rs` (the types, the evaluators,
  the five list entries and the test module), `style/device/servo.rs` (the
  field, its default, the accessors and `forced_colors`) and
  `stylo_atoms/static_atoms.txt` (the five atoms).
- **Fork tests.** `servo_device_media_features_evaluate`.
- **Viper proof.** `servo_device_media_features_take_the_config`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `vertical-align-longhand`

- **Problem.** Upstream parses `vertical-align` only as CSS Inline 3's
  shorthand of `alignment-baseline`, `baseline-shift` and
  `baseline-source` (section 4.2, a Working Draft), so a computed
  `alignment-baseline` cannot tell an author's declaration of it from a
  `vertical-align` one, and `vertical-align` resets `baseline-source`. CSS
  2.1 (section 10.8.1) and SVG 1.1 (section 10.9.2) define `vertical-align`
  as one property, with `alignment-baseline` and `baseline-shift` apart
  from it; an embedder had no way to parse that model.
- **Change.** `ParseOptions::vertical_align_longhand`, default `false`
  (upstream's behaviour). When set:
  - `vertical-align` takes CSS 2.1's grammar: one alignment keyword
    (`baseline`, `text-top`, `text-bottom`, `middle`) or one shift (`sub`,
    `super`, `top`, `bottom`, a length or a percentage), never `center`,
    `first` or `last` or two values; it still declares the box's
    `alignment_baseline`, `baseline_shift` and `baseline_source` (the last
    `auto`), which then hold its value alone, so layout reads the first two
    as before;
  - a declaration of `alignment-baseline`, `baseline-shift` or
    `baseline-source` declares the internal longhand
    `-x-alignment-baseline`, `-x-baseline-shift` or `-x-baseline-source`
    instead, CSS-wide keywords and `var()` included, so each cascades on
    its own; `-x-alignment-baseline` takes SVG 1.1's initial value `auto`
    with servo's alignment keywords (`baseline`, `text-bottom`, `middle`,
    `text-top`), and `-x-baseline-source` affects layout as
    `baseline-source` does: since the box's `baseline_source` is then
    always `auto`, a layout reads `-x-baseline-source` where the box's is
    `auto`, which is exact in both models (without the option nothing
    declares the internal longhand).

  The internal longhands are not enabled in content: no sheet names them,
  and `all` does not reset them (nor, so, `baseline-source` for layout). A
  declaration block serializes them by their internal names, and its
  `getPropertyValue`, `setProperty` and `removeProperty` of the public
  names miss them. Sheets parsed without the option (the user-agent
  sheets) keep the shorthand. A value substituted from `var()` in
  `vertical-align` parses as without the option, as for `value_aliases`.
- **Spots.** `style/stylesheets/parse_options.rs` (the field, its default,
  comparison and debug output, `declared_id`, public so an embedder reads
  the three computed values where they are held, and the test module),
  `style/properties/mod.rs` (`parse_value_into` asks `declared_id`),
  `style/properties/shorthands.rs` (CSS 2.1's grammar in
  `vertical_align::parse_value`) and `style/properties/longhands.toml` (the
  three internal longhands, servo only; `-x-baseline-source` with
  `baseline-source`'s layout damage).
- **Fork tests.** `vertical_align_longhand_default_keeps_the_shorthand`,
  `vertical_align_longhand_separates_the_parts` and
  `vertical_align_longhand_options_compare`.
- **Viper proof.** `vertical_align_longhand_parts_cascade_apart`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Embedder control, so a candidate; a draft goes to the
  Viper owner first.

## Patch `engine-gates`

- **Problem.** Upstream builds 46 standard longhands and 13 shorthands for
  Gecko only (`engine = "gecko"`), so a servo build's parser drops their
  declarations and its computed style has no value for them, although
  their specifications define them for every engine. The longhands:
  `scroll-snap-type`, `scroll-snap-align`, `scroll-snap-stop` and the sixteen
  `scroll-margin-*` and `scroll-padding-*` longhands (CSS Scroll Snap 1);
  `break-before`, `break-after`, `break-inside` (CSS Fragmentation 3);
  `column-fill`, `column-rule-color`, `column-rule-style`,
  `column-rule-width` (CSS Multi-column 1); `contain-intrinsic-width`,
  `-height`, `-inline-size`, `-block-size` (CSS Box Sizing 4);
  `offset-anchor`, `offset-distance`, `offset-position`, `offset-rotate`
  (CSS Motion Path 1); `overflow-anchor` (CSS Scroll Anchoring 1);
  `anchor-name`, `anchor-scope`, `position-anchor`, `position-try-order`,
  `position-visibility` (CSS Anchor Positioning 1); `resize` (CSS UI 4);
  `scrollbar-gutter` (CSS Overflow 3); `line-clamp` (CSS Overflow 4, the
  longhand of `-webkit-line-clamp`); `shape-outside`, `shape-margin`,
  `shape-image-threshold` (CSS Shapes 1). The shorthands: `scroll-margin`,
  `scroll-margin-block`, `scroll-margin-inline`, `scroll-padding`,
  `scroll-padding-block`, `scroll-padding-inline`, `page-break-before`,
  `page-break-after`, `page-break-inside`, `offset`,
  `contain-intrinsic-size`, `column-rule` and `-webkit-line-clamp`.
- **Problem, second group.** Likewise 48 standard longhands of paint,
  text, fonts, SVG, ruby and scroll-driven timelines: `accent-color` and
  `field-sizing` (CSS UI 4); `font-palette`, `font-synthesis-small-caps`,
  `font-synthesis-style` and `font-variant-emoji` (CSS Fonts 4); `hyphens`
  (CSS Text 3), `hyphenate-character`, `hyphenate-limit-chars` and
  `text-autospace` (CSS Text 4); `text-emphasis-color`,
  `text-emphasis-position` and `text-emphasis-style` (CSS Text Decoration
  3) and `text-decoration-skip-ink` (CSS Text Decoration 4);
  `dominant-baseline`, `initial-letter`, `text-box-edge` and
  `text-box-trim` (CSS Inline 3); `ruby-align` and `ruby-position` (CSS
  Ruby 1); `text-combine-upright` (CSS Writing Modes 3);
  `image-orientation` (CSS Images 3); `print-color-adjust` (CSS Color
  Adjustment 1); `scroll-timeline-axis`, `scroll-timeline-name`,
  `view-timeline-axis`, `view-timeline-inset`, `view-timeline-name` and
  `timeline-scope` (Scroll-driven Animations 1); `flood-color`,
  `flood-opacity` and `lighting-color` (Filter Effects 1); `clip-rule`
  (CSS Masking 1); `color-interpolation`, `color-interpolation-filters`,
  `marker-start`, `marker-mid`, `marker-end`, `paint-order`,
  `shape-rendering`, `stop-color`, `stop-opacity`, `text-anchor` and
  `vector-effect` (SVG 2); `math-shift` (MathML Core); and
  `-webkit-text-fill-color`, `-webkit-text-stroke-color` and
  `-webkit-text-stroke-width` (the Compatibility Standard).
- **Problem, third group.** `word-break`'s `break-word` keyword, which CSS
  Text 3 section 5.2 keeps for compatibility (`normal` with
  `overflow-wrap: anywhere`, whatever `overflow-wrap` is), was a variant
  of `WordBreak` for Gecko only, so servo builds dropped
  `word-break: break-word`.
- **Change.** The `engine = "gecko"` line of each goes (the Gecko
  preference and FFI names stay, which servo builds ignore), and the
  `offset` and `column_rule` modules of `shorthands.rs` lose their
  `#[cfg(feature = "gecko")]`. Nothing else changes: the value types were
  already built for both engines, and a servo layout that does not use a
  value ignores it. The longhands keep upstream's `affects` (layout,
  overflow, paint or none), so their restyle damage is upstream's. The
  second group's 48 longhands lose their `engine = "gecko"` line the same
  way, and `FontSynthesisStyle` and `FontPalette` derive `Deserialize` and
  `Serialize`, which servo builds need of every longhand's specified value
  (as `FontSynthesis` and `CustomIdent` already do); their shorthands
  (`marker`, `text-emphasis`, `-webkit-text-stroke`, `font-synthesis`,
  `text-box`, `scroll-timeline` and `view-timeline`) keep their gates.
  In the third group `WordBreak::BreakWord` loses its
  `#[cfg(feature = "gecko")]`; it computes and serializes as itself, and
  laying it out is the embedder's.
- **Known difference (not patched).** Stylo's `BreakBetween` has no
  `column`, `avoid-page`, `avoid-column`, `recto` or `verso` in either
  build, though CSS Fragmentation 3 section 3.1 defines them, so
  `break-before: column` is still dropped; `BreakWithin` has all four of
  its values. Viper registers the gap; a later patch of the grammar is its
  own row (since Viper STYLO-PIN-C, `servo-paged-media` adds the five). In the second group, servo builds' `font` and `font-variant`
  shorthands still leave out `font-variant-emoji` (upstream's
  `extra_gecko_sub_properties`), so they do not reset it, though CSS Fonts
  4 makes it a sub-property of both; and its seven shorthands above are
  still dropped. A later patch of the shorthands would be its own change.
- **Spots.** `style/properties/longhands.toml` (46 entries, the reason in
  full at `scroll-snap-type`), `style/properties/shorthands.toml` (13
  entries), `style/properties/shorthands.rs` (two module gates) and
  `style/properties/declaration_block.rs` (the test module); second group:
  `style/properties/longhands.toml` (48 entries, the reason in full at
  `accent-color`) and `style/values/specified/font.rs` (two derives);
  third group: `style/values/specified/text.rs` (`WordBreak`) and the
  test module.
- **Fork tests.** `engine_gates_parse_the_standard_longhands`,
  `engine_gates_parse_the_shorthands`, for the second group
  `engine_gates_parse_the_paint_and_text_longhands` and for the third
  `engine_gates_parse_word_break_break_word`; all 58 `stylo` library
  tests pass.
- **Viper proof.** `engine_gates`, which computes values of the
  longhands through Viper's cascade and `computed_value`, `word-break:
  break-word` included. For the second group, Viper's parse and
  properties case suites, through `CSS.supports`, until its computed
  values are reported.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `normal-color-scheme-option`

- **Problem.** CSS Color Adjustment 1 section 2.1 says an element whose
  `color-scheme` is `normal` is not aware of colour schemes and is rendered
  with the user agent's default scheme. Upstream's servo `Device` answers
  `normal` (no scheme listed) like `light dark` (both listed): with the
  user's preferred scheme, so under a dark preference a page that lists no
  scheme gets the dark system colours (`CanvasText` white) and the dark
  branch of `light-dark()`, and an embedder cannot keep such a page's
  authored contrast.
- **Change.** `NormalColorScheme` (`#[non_exhaustive]`: `Preferred`, the
  default and upstream's answer, `Light`, `Dark`), the embedder's choice,
  kept by the servo `Device` (`set_normal_color_scheme`,
  `normal_color_scheme`). `is_dark_color_scheme` reads it only when
  neither `light` nor `dark` is listed; a single listed scheme and
  `light dark` keep upstream's answers. `Device::new` keeps its
  signature. Like `set_color_scheme`, a change needs the embedder to
  restyle.
- **Spots.** `style/device/servo.rs` (the type, the field, its default,
  the accessors, the branch in `is_dark_color_scheme` and the test
  module).
- **Fork tests.** `normal_color_scheme_option_decides_normal_only`; all 52
  `stylo` library tests pass.
- **Viper proof.** `normal_color_scheme_takes_the_config`, which computes
  `color: CanvasText` through Viper's cascade under a dark preference.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Embedder control, so a candidate; a draft goes to the
  Viper owner first.

## Patch `animation-names-continue`

- **Problem.** CSS Animations 1 section 3 runs one animation for each name
  of `animation-name`. Upstream's servo `maybe_start_animations` walks the
  names, and when a name matches an animation the element already runs it
  updates that animation and returns from the whole function. Every name
  after it is then neither started nor updated: `animation: k 10s, m 1s`
  set on an element that runs `k` never starts `m`, and a later name's
  changed `animation-*` values (a pause, a new duration) are ignored.
- **Change.** The loop over the names is labelled, and the match goes on
  with the next name (`continue 'names`) instead of returning. A name
  without a running animation is pushed as before.
- **Spots.** `style/servo/animation.rs` (`maybe_start_animations`: the
  loop's label and the `continue`).
- **Fork tests.** None: starting an animation needs a `TElement`, a
  stylist and a style resolver, which the fork's tests do not build. All
  53 `stylo` library tests pass.
- **Viper proof.** `css_animation_cases` (the `animation` test binary),
  cases `name-added` (a name added after a running one starts at the
  restyle) and `later-name-paused` (pausing the second name keeps its
  value); both fail without the patch.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `pseudo-animation-rule`

- **Problem.** CSS Transitions 1 section 3 starts a transition by comparing
  the before-change style with the after-change style, which includes the
  element's running animations, so a base value changed under a running
  animation starts no transition. Upstream's `match_pseudo` matches an
  eager pseudo-element (`::before`, `::after`) with no animation
  declarations, so in servo builds, where a pseudo-element is not an
  element of its own and its animations are applied after matching, the
  pseudo-element's after-change style lacks them and such a change starts
  a transition.
- **Change.** `TElement::pseudo_animation_rule(context, pseudo)`, the
  animation rule of the element's pseudo-element, with a default of none
  (upstream's answer). `match_pseudo` passes it as the animations
  declarations (the transitions stay none, as for upstream's servo
  `transition_rule`), so the matched pseudo-element style holds the
  animations level. Servo's `process_animations_for_pseudo` then replaces
  that level with the set's current values as before, but without its
  early return on an empty set: upstream's return was safe only while no
  pseudo-element's rule node had an animations level, and with it a
  pseudo-element whose last animation is cancelled kept the value matched
  before the cancel. An unchanged rule node still returns before the
  recascade. Upstream's comment on traversing the pseudo-elements stays.
- **Spots.** `style/dom.rs` (the trait method and its default),
  `style/style_resolver.rs` (`match_pseudo`) and `style/matching.rs`
  (servo's `process_animations_for_pseudo`, the early return).
- **Fork tests.** None: matching a pseudo-element needs a `TElement` and a
  stylist, which the fork's tests do not build. All 53 `stylo` library
  tests pass.
- **Viper proof.** `css_animation_cases` (the `animation` test binary),
  cases `pseudo-transition-under-animation` (a `::before`'s opacity changed
  under its running animation starts no transition; it fails without the
  patch and Viper's `pseudo_animation_rule`) and `pseudo-animation-removed`
  (a `::before`'s removed animation leaves its value; it fails with the
  early return kept).
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `animation-name-entries`

- **Problem.** CSS Animations 1 section 2 runs one animation for each entry
  of `animation-name`; the same name may be listed more than once, and a
  changed list is matched against the running animations from its last
  entry to its first, each entry taking the last running animation of its
  name that no later entry took. Upstream's servo `maybe_start_animations`
  matched a running animation by its name alone, so
  `animation: k 1s, k 2s` ran one animation (both entries updated it, the
  later one last), and `Animation::is_cancelled_in_new_style` read the
  first entry of the name.
- **Change.** `Animation` gains `name_index`: its entry among the entries
  of `animation-name` listing its name, counted from the last (0 for the
  last). `maybe_start_animations` gives each new animation its entry's
  index and updates the running animation only when the name and the
  index both match, so a name listed before a running one of that name
  starts a new animation and the running one goes on as the later entry.
  `is_cancelled_in_new_style` reads the animation's own entry, so an entry
  removed from the list (or set to a zero duration) cancels its own
  animation only. Two private helpers give an entry's index and the entry
  of an index.
- **Spots.** `style/servo/animation.rs` (`Animation`'s field,
  `is_cancelled_in_new_style`, the helpers `name_index` and `name_entry`,
  and `maybe_start_animations`: the new field and the match).
- **Fork tests.** None: starting an animation needs a `TElement`, a
  stylist and a style resolver, which the fork's tests do not build. All
  53 `stylo` library tests pass.
- **Viper proof.** `css_animation_cases` (the `animation` test binary),
  cases `name-repeated` (`animation: k 1s, k 2s` runs two animations with
  their own events, the later winning) and `name-repeated-added` (a `k`
  listed before a running `k` starts a new animation and the running one
  goes on, winning); both fail without the patch.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `minimum-logical-font-size`

- **Problem.** CSS Fonts 4 leaves a minimum font size to the user agent.
  A minimum that keeps a page's own small sizes, and raises only the
  sizes the page derived from the user's default font size (a size
  keyword, or a size relative to one), needs to know which sizes follow
  the default. Upstream keeps the keyword a size derives from
  (`KeywordInfo`) through `em`, percentages, `smaller` and `larger` only,
  for recomputing keyword sizes, and loses it through `ex`, `ch` and the
  other font-relative units; the servo `Device` has no minimum.
- **Change.** In servo builds `KeywordInfo` gains `follows_default`: true
  for a size keyword; for `smaller`, `larger`, a percentage and a
  font-relative length other than `rem`, the parent's flag; false for an
  absolute, viewport or container length, `rem` and a math function. The
  `Device` gains `set_minimum_logical_font_size` and
  `minimum_logical_font_size` (default `None`, upstream's answer). When a
  minimum is set, `FontSize::to_computed_value_against` clamps the used
  size of a size that follows the default to it; the computed size, which
  children's percentages and em lengths use, stays as computed. The flag
  is `#[animation(constant)]` and skipped in serialization. Like the
  other `Device` settings, a change applies to the sizes computed after
  it, so the embedder restyles.
- **Known differences (not patched).** An animated or transitioned font
  size, and one from a resolved value, follows nothing, so it is not
  clamped; the clamp ignores zoom (it compares the zoomed computed size);
  and the root's inherited initial size is the embedder's (it builds the
  initial font).
- **Spots.** `style/values/specified/font.rs` (`KeywordInfo`'s field,
  `new`, `compose`, the end of `to_computed_value_against` and
  `FontSize::follows_default`); `style/device/servo.rs` (the field, its
  default, the accessors and the test module).
- **Fork tests.** `minimum_logical_font_size_clamps_sizes_that_follow_the_default`:
  18 sizes under a parent that follows the default or not, with and
  without a minimum, each with its computed size, used size and flag.
- **Viper proof.** `stylo_pin_b::minimum_logical_font_size_flags_and_no_minimum`
  (the cascade test binary): the flags through Viper's cascade, and with
  no minimum, Viper's configuration at this pin, the used size equal to
  the computed size.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Embedder control, so a candidate; a draft goes to the
  Viper owner first.

## Patch `servo-content-language`

- **Problem.** None in code. HTML sections 3.2.6.2 and 15.3 give an
  element the language of its nearest inclusive ancestor with `lang`, and
  font selection and font metrics read it. Servo builds already compute
  it: `-x-lang` is a prioritary, inherited font longhand in both builds;
  an embedder gives it as a presentational hint (no stylesheet can set
  it, since it is enabled nowhere), every descendant inherits it, and the
  font metrics provider receives it in the `Font` it measures. With no
  hint it is empty.
- **Change.** None; the fork test pins the behaviour, so that a rebase
  that loses it fails.
- **Spots.** `style/device/servo.rs` (the test module).
- **Fork tests.** `servo_content_language_is_a_hint_inherited_and_measured`:
  the hint, its inheritance, a nearer hint winning, `1ex` measured in the
  hinted language's font by a provider that reads it, and a stylesheet
  that cannot set it.
- **Viper proof.** `stylo_pin_b::servo_content_language_is_empty_without_a_hint`:
  Viper gives no hint at this pin, so every element's language is empty;
  Viper's task B21a gives `lang` as the hint, with its own tests.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Nothing to offer: the test pins upstream's behaviour.

## Patch `text-autospace-initial`

- **Problem.** CSS Text 4 defines `text-autospace` with the initial value
  `normal`; upstream's is `no-autospace`, so an element no rule styles
  computed the wrong value.
- **Change.** The longhand's `initial` is `TextAutospace::NORMAL`.
- **Spots.** `style/properties/longhands.toml` (one entry) and
  `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `text_autospace_initial_is_normal`.
- **Viper proof.** `stylo_pin_b::text_autospace_initial_is_normal`: an
  unstyled element's computed `text-autospace` through Viper's cascade.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-standard-pseudo-elements`

- **Problem.** Servo builds have no variant for 13 standard
  pseudo-elements: CSS Pseudo-Elements 4's `::target-text`,
  `::spelling-error`, `::grammar-error` and `::search-text`, the CSS
  Custom Highlight API's `::highlight()`, CSS Overflow 5's
  `::scroll-marker`, `::scroll-marker-group`, `::scroll-button()` and
  `::column`, CSS View Transitions 1's `::view-transition`, and HTML's
  `::picker()`, `::picker-icon` and `::checkmark`. An embedder's
  `SelectorNames` (`selector-names-hook`) could admit them only as
  `Unmatched`, whose names share one index, so all their rules were in
  one bucket and none could be cascaded as its own pseudo-element.
- **Change.** A variant for each, before `Unmatched` (indices 23 to 35;
  `Unmatched` is 36 and `PSEUDO_COUNT` 37), cascading lazily. The three
  functional ones hold their argument as serialized (`Highlight`,
  `ScrollButton`, `Picker`), serialize as `::name(argument)` and answer
  `has_argument`, so their bucket's rules are matched again against the
  argument. `::highlight()` answers `is_highlight` and `::target-text`
  `is_target_text`, so both are lazily painted highlight pseudo-elements
  in invalidation. They accept the user-action pseudo-classes (Selectors 4
  section 3.6.3: allowed unless a pseudo-element's specification says
  otherwise); none is element-backed or restricts properties. A new
  `is_servo_standard` names them. Servo's own parser does not build them:
  without a hook the names are refused, as upstream does; an embedder's
  `SelectorNames` builds them. `pseudo_none_array` builds its array with
  `std::array::from_fn`, since an array of more than 32 items has no
  `Default`.
- **Spots.** `style/servo/selector_parser.rs`: the enum, `PSEUDO_COUNT`,
  `ToCss`, `accepts_state_pseudo_classes`, `index`, `pseudo_none_array`,
  `cascade_type`, `is_highlight`, `has_argument`, `is_target_text`,
  `is_servo_standard`, the index test's list and the test module.
- **Fork tests.** `servo_standard_pseudo_elements_serialize_and_cascade_lazily`,
  `servo_standard_pseudo_elements_have_their_own_buckets` (a
  `PerPseudoElementMap` holds each apart from `Unmatched`, a functional
  one's arguments sharing one) and
  `servo_standard_pseudo_elements_stay_unparsed_without_names`; and
  `selector_names_hook_indices_stay_distinct` lists them.
- **Size.** 126 code lines, over the patch rules' target of 100: each
  of the 13 variants is listed in the enum, `ToCss`, `index`,
  `cascade_type` and `is_servo_standard`.
- **Viper proof.** `stylo_pin_b::servo_standard_pseudo_elements_have_their_own_variants`.
  Viper's Basic names still build `Unmatched` at this pin; Viper's task
  B18d builds the variants and computes each.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Candidate; a draft goes to the Viper owner first.

## Patch `selectors-host-context`

- **Problem.** CSS Scoping 1 section 3.2.3 defines
  `:host-context(<compound-selector>)`: in the context of a shadow tree it
  matches the shadow host when its argument matches the host or one of the
  host's shadow-including ancestors. Upstream `selectors` has no
  component for it, so servo's parser refused the name, and `compound_matches_featureless_host`
  lets only `:host`, `:host()`, `:is()`, `:where()`, `:not()`, `:scope` and
  pseudo-elements match the featureless host, so no embedder name could
  match it either.
- **Change.** A `Parser` hook, `parse_host_context` (default `false`, so
  every other parser keeps upstream's answer), and a component,
  `Component::HostContext(Selector)`, parsed where `:host()` is (refused
  after a pseudo-element; the argument one compound selector with no
  pseudo-element), ignoring the default namespace as `:host` does, and
  serialized as `:host-context(…)`. `matches_host_context` matches only the
  context's shadow host, and then the compound against the host and each
  shadow-including ancestor in turn (an element's parent, or at a shadow
  root that root's host), nested and not featureless, as `:host()` matches
  its own. Its specificity is a pseudo-class's plus its argument's (section
  3.2.3), with `:host()`'s flags; `compound_matches_featureless_host`
  accepts it, so `matches_featureless_host` files a rule whose subject is
  `:host-context()` with a shadow root's host rules; `is_host` answers it;
  the visitor, parent-selector replacement and `MallocSizeOf` handle its
  compound. Rule buckets need nothing: `find_bucket`'s default puts it in
  the universal bucket, unmatched by the bucket. Servo's `SelectorParser`
  enables it. Invalidation is upstream's: a change of the host itself
  invalidates through the host's shadow root's map, but a change of an
  ancestor is not looked up in the maps of shadow roots below it, so an
  embedder restyles those itself (Viper restyles a document with shadow
  roots from scratch after a mutation).
- **Spots.** `selectors/parser.rs`: the hook, the variant, `is_host`, the
  visitor, `replace_parent_on_selector`, `ToCss`, the parse and the
  default-namespace exception, and the test parser's switch;
  `selectors/matching.rs`: `compound_matches_featureless_host`,
  `matches_simple_selector` and `matches_host_context`;
  `selectors/builder.rs`: the specificity; `style/servo/selector_parser.rs`:
  the hook; `malloc_size_of/lib.rs`: the arm.
  `style/stylesheets/parse_options.rs`: the `selector-names-hook` tests
  whose test hook named `:host-context()` name `:made-up-context()` instead,
  and servo's parser now accepts `:host-context(div)` without a hook.
- **Fork tests.** `host_context_parses_a_compound_selector` and
  `host_context_specificity_and_featureless_host` (`selectors`).
- **Viper proof.** `shadow_host_context::host_context_matches_by_the_host_or_an_ancestor`
  (the gate's), with the rest of `viper-style`'s
  `tests/shadow_host_context.rs`: the cascade from a shadow root's own sheet by the host and by ancestors,
  through nested hosts and a closed root, the specificity of WPT
  `css/css-shadow/host-context-specificity-001.html`, the DOM selector APIs
  and restyles after a change.
- **Size.** 112 code lines, over the patch rules' target of 100: a new
  component is handled in ten spots across three crates (parser,
  serialization, specificity, matching, the featureless host, the
  visitor, parent replacement, the default namespace, `is_host` and
  `MallocSizeOf`), comments included.
- **Commands.** `cargo test -p selectors`, `cargo test -p stylo --features
  servo --lib`.
- **Upstream.** Candidate; a draft goes to the Viper owner first.

## Patch `system-color-palette`

- **Problem.** CSS Color 4 section 6.2 defines nineteen system colours
  (`Canvas`, `CanvasText`, `LinkText` and the others) whose values come
  from the user agent and its platform, one set per colour scheme.
  Upstream's servo `Device::system_color` fixes them in a match, one light
  and one dark table, so an embedder cannot give a device's own colours.
- **Change.** A new module, `device/system_colors.rs`: `SystemColors`, the
  nineteen values of one scheme as named `AbsoluteColor` fields, with
  `get`, which answers a deprecated colour (section 6.2.1) by the colour
  that section maps it to, as upstream's match did (two of its rows were
  off, which `deprecated-system-colors` corrects); and
  `SystemColorPalette`, a `light` and a `dark` table, whose `Default` is
  upstream's values, moved from the match unchanged. The servo `Device`
  keeps one (`set_system_colors`, `system_colors`), the default unless the
  embedder sets another; `system_color` reads the table of the used scheme
  (`is_dark_color_scheme`, unchanged). `Device::new` keeps its signature.
  Like `set_color_scheme`, a change needs the embedder to restyle.
- **Spots.** `style/device/system_colors.rs` (new: the types, the
  default, the mapping and the tests); `style/device/mod.rs` (the module);
  `style/device/servo.rs` (the import, the field, its default, the
  accessors and `system_color`'s body).
- **Fork tests.** `system_color_palette_defaults_to_upstreams_values` and
  `system_color_palette_is_the_embedders_per_scheme` (every system colour,
  deprecated ones included, under both schemes).
- **Viper proof.** `system_color_palette_reaches_the_cascade`, which
  computes system colours through Viper's cascade under a configured
  palette in both schemes.
- **Size.** 209 added code lines, over the patch rules' target of 100, and
  102 removed: upstream's match moves into the module as the two tables of
  the default (49 lines) and `get`'s mapping (48 lines), and the nineteen
  fields each carry their documentation, comments included.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Embedder control, so a candidate; a draft goes to the
  Viper owner first.

## Patch `servo-scrollbars-margin-trim`

- **Problem.** CSS Scrollbars Styling 1 defines `scrollbar-color`
  (section 2) and `scrollbar-width` (section 3) for every user agent;
  upstream builds both longhands in servo builds but behind its
  `layout.unimplemented` preference, which servo builds never set, so a
  servo build's parser dropped their declarations and every element
  computed `auto`. CSS Box 4's `margin-trim` (section 4) was built for
  upstream's other build only (`engine = "gecko"`).
- **Change.** The `servo_pref` line of the two scrollbar longhands and the
  `engine` line of `margin-trim` go; nothing else changes. The value types
  were already built for both engines (`margin-trim` keeps upstream's
  block-axis grammar: `none`, `block`, `block-start`, `block-end`), the
  longhands keep upstream's `affects`, and painting or laying them out is
  the embedder's.
- **Spots.** `style/properties/longhands.toml` (three entries, the reason in
  full at `scrollbar-color`) and `style/properties/declaration_block.rs`
  (the test module).
- **Fork tests.** `servo_scrollbars_margin_trim_parse` (the values each
  parses and refuses) and `servo_scrollbars_margin_trim_initial_values`.
- **Viper proof.** `stylo_pin_c::servo_scrollbars_margin_trim_compute`,
  which computes the three through Viper's cascade (`scrollbar-color`
  inherited, the other two not).
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-paged-media`

- **Problem.** CSS Paged Media 3's `@page` rule (section 3) parsed in
  upstream's other build only (`"page" if cfg!(feature = "gecko")`), and
  its `size` descriptor (section 7.1) was that build's longhand, so a
  servo build dropped every `@page` rule and no embedder could read a
  page's size or margins; the page's style was computed only through that
  build's anonymous page box. CSS Fragmentation 3 section 3.1 gives
  `break-before` and `break-after` the values `avoid-page`, `recto`,
  `verso`, `avoid-column` and `column`, which upstream's `BreakBetween`
  lacks in both builds (the `engine-gates` known difference).
- **Change.** `@page` parses in servo builds, with its page selectors and
  the declarations its rule type allows (the margins and, now built,
  `size`); its margin at-rules stay the other build's (behind their
  preference). The stylist already files the rules (`PageRuleMap`);
  `Stylist::compute_for_page` (servo builds) cascades the `@page` rules of
  every origin that match a page's name and pseudo-classes, in specificity
  order, over the root element's style. `BreakBetween` gains the five
  values, each computing as itself; the legacy `page-break-*` shorthands
  refuse them and serialize nothing for them, as for `always`. Servo's
  `ComputedValues` grows from 248 to 256 bytes (the page struct).
- **Spots.** `style/stylesheets/rule_parser.rs` (the at-rule name),
  `style/properties/longhands.toml` (`size`), `style/stylist.rs`
  (`compute_for_page`), `style/values/specified/box.rs` (`BreakBetween`
  and its two legacy functions), `style/properties/properties.mako.rs`
  (the size test) and `style/stylesheets/page_rule.rs` (the test module).
- **Fork tests.** `servo_paged_media_parses_page_rules` (three `@page`
  rules: their selectors, declared longhands and matching of a first left
  page) and `servo_paged_media_break_values_and_size` (the five values, the
  legacy shorthands, and `size` refused in a style rule). The fork's tests
  build no `TElement`, so `compute_for_page` is tested in Viper:
  `viper-style`'s crate-internal
  `cascade::document::stylo_pin_c_tests::compute_for_page_cascades_the_matching_page_rules`
  (the rule without a selector, `:first` over it, and a named left page).
- **Viper proof.** `stylo_pin_c::servo_paged_media_parses_page_rules_and_break_values`:
  CSSOM lists the `@page` rules with their selectors and descriptors, and
  the break values compute through Viper's cascade. Viper's task
  PAGE-STYLE-1 reads the page's style with `compute_for_page`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `pseudo-element-hooks`

- **Problem.** CSS Pseudo-Elements 4 (sections 2 and 4.3) and CSS Lists 3
  (section 3.1.1) name the properties that apply to `::first-letter`,
  `::first-line`, `::placeholder` and `::marker`, and the user agent sets
  styles of its own on a pseudo-element, some of them derived after the
  cascade (CSS Lists 3 lays a marker out by its list item's
  `list-style-position`; CSS Position 4 computes a top-layer box's
  position). Upstream fixes each restriction in the engine (the
  `APPLIES_TO_*` flags, applied to author and user rules) and adjusts no
  pseudo-element after the cascade in servo builds, so an embedder can
  neither widen a restriction (an author's `letter-spacing` on `::marker`)
  nor set a value its user agent derives.
- **Change.** A new module, `device/pseudo_element_hooks.rs`:
  `PseudoElementHooks`, by pseudo-element index the longhands that apply in
  author and user rules (`Some(set)`) or every longhand (`None`), in place
  of the engine's set, and an optional `PseudoElementAdjuster`, a trait the
  embedder implements, called with the pseudo-element, the originating
  element's namespace and local name (`OriginatingElement`, from the
  ultimate originating element, also when the element backs the
  pseudo-element), the style
  builder and the longhands an author or user declared. The servo `Device`
  keeps one (`set_pseudo_element_hooks`, `pseudo_element_hooks`), the
  default the engine's sets and no adjuster; `Device::pseudo_element_restriction`
  answers the cascade (the engine's set in the other build).
  `LonghandIdSet::with_restriction_flag` gives the engine's set of a flag,
  generated with the flags. The cascade's declaration filter asks the
  device, a style under a restriction is never put in or taken from the
  rule cache (any pseudo-element may now have one), and `StyleAdjuster`
  runs the adjuster last before the position-try tactic, after the
  engine's adjustments. Like the other `Device` settings, a change needs
  the embedder to restyle.
- **Spots.** `style/device/pseudo_element_hooks.rs` (new: the types and
  the tests); `style/device/mod.rs` (the module and
  `pseudo_element_restriction`); `style/device/servo.rs` (the import, the
  field, its default and the accessors); `style/properties/cascade.rs`
  (`DeclarationIterator`'s set and `cascade_rules`' cache condition);
  `style/rule_cache.rs` (`find`); `style/properties/properties.mako.rs`
  (`with_restriction_flag`); `style/style_adjuster.rs`
  (`adjust_for_pseudo_element_hooks` and its call).
- **Fork tests.** `pseudo_element_hooks_default_to_the_engines_sets` and
  `pseudo_element_hooks_take_the_embedders_sets`. The fork's tests build
  no `TElement`, so the cascade through the hooks is tested in Viper:
  `viper-style`'s crate-internal
  `cascade::document::stylo_pin_c_tests::pseudo_element_hooks_reach_the_cascade_and_the_adjuster`
  (a widened `::marker` set applies an author's `letter-spacing`, and the
  adjuster's `display` is computed, given the pseudo-element, the `li` and
  the author's longhands).
- **Viper proof.** `stylo_pin_c::pseudo_element_hooks_keep_the_engines_sets`:
  with no hook set, Viper's configuration at this pin, the default hooks
  are the engine's sets, and an author's `::marker` and `::placeholder`
  rules apply only those sets' properties. Viper's task B18e
  (STY-MARKER-1) sets the hooks from its configuration, with its tests.
- **Size.** 200 added code lines, over the patch rules' target of 100: a
  new module of two types and a trait, each documented, used in six spots
  across five files, comments included.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Embedder control, so a candidate; a draft goes to the
  Viper owner first.

## Patch `servo-remaining-media-features`

- **Problem.** Upstream's servo media feature list lacks twenty features
  of Media Queries 4 and 5: `color` (Media Queries 5 section 6.1),
  `color-index` (6.2), `monochrome` (6.3), `grid` (5.3), `update` (5.4),
  `overflow-block` (4.5), `overflow-inline` (4.6), `device-aspect-ratio`
  (appendix A, deprecated but still defined),
  `horizontal-viewport-segments` (4.7), `vertical-viewport-segments` (4.8),
  `display-mode` (4.9), `environment-blending` (5.5), `inverted-colors`
  (6.6), `nav-controls` (7.4), `video-color-gamut` (8.1),
  `video-dynamic-range` (8.2), `prefers-reduced-transparency` (12.2),
  `prefers-reduced-data` (12.7), `prefers-bold-text` (12.6) and
  `ua-color-scheme` (12.5.1). A query on one parses as
  `<general-enclosed>` and is unknown (upstream's gecko build reads most of
  them from its document).
- **Change.** A new module, `servo/remaining_media_features.rs`: the
  keyword types (`Update`, `OverflowBlock`, `OverflowInline`,
  `DisplayMode`, `EnvironmentBlending`, `InvertedColors`, `NavControls`,
  `PrefersReduced` for both reduction preferences, `PrefersBoldText`; the
  video features reuse `ColorGamut` and `DynamicRange`, `ua-color-scheme`
  `PrefersColorScheme`), `RemainingMediaFeatures`, the embedder's settings
  (`#[non_exhaustive]`, so later fields stay compatible), and the
  evaluators. The default is a conventional browser on a color screen:
  `color` 8, `color-index` 0, `monochrome` 0, `grid` 0, `update: fast`,
  `overflow-block: scroll`, `overflow-inline: scroll`, one viewport segment
  each way, `display-mode: browser`, `environment-blending: opaque`,
  `inverted-colors: none`, `nav-controls: back`, `video-color-gamut: srgb`,
  `video-dynamic-range: standard`, `no-preference` for the three
  preferences, and `ua-color-scheme` the device's `prefers-color-scheme`.
  `device-aspect-ratio` is the device's width to its height. The servo
  `Device` keeps the settings (`set_remaining_media_features`,
  `remaining_media_features`), and the twenty join the list with their
  atoms. In a boolean context a feature matches unless its value is `0`,
  `none` or `no-preference` (Media Queries 5's boolean-context rule); a
  video gamut or range matches every value up to the device's, as
  `color-gamut` does. `ParseOptions::unknown_media_features` names the
  media features (any, compared ASCII case-insensitively, without a
  `min-`, `max-` or `-webkit-` prefix) the parser leaves unknown, as if the
  list lacked them; container features are not affected. Its default is
  `REMAINING_MEDIA_FEATURES`, the twenty, so the default options parse
  every media query as upstream does: an embedder evaluates them by
  setting the features it leaves unknown, often none.
- **Spots.** `style/servo/remaining_media_features.rs` (new: the types, the
  settings, the evaluators and the tests); `style/servo/mod.rs` (the
  module); `style/servo/media_features.rs` (the import, the twenty list
  entries, and the device helper of `device_media_features_tests` made
  visible to the module's tests); `style/device/servo.rs` (the import, the
  field, its default and the accessors);
  `style/stylesheets/parse_options.rs` (the option, its default, `PartialEq`
  and `Debug`); `style/queries/feature_expression.rs` (the parser's check);
  `stylo_atoms/static_atoms.txt` (nineteen atoms; `color` was there).
- **Fork tests.** `servo_remaining_media_features_evaluate` (each feature
  under the defaults and under changed settings, in a boolean context too,
  and invalid values) and
  `servo_remaining_media_features_default_to_unknown` (the default options
  leave each unknown, negated too; any feature may be left unknown).
- **Viper proof.** `stylo_pin_d::servo_remaining_media_features_stay_unknown_under_basic`:
  the engine evaluates them with no feature left unknown, and under Basic,
  which sets neither the settings nor the option at this pin, every one
  stays unknown in `matchMedia`'s lists and `@media` rules. Viper's
  STY-MQ-REST-1 sets both from its configuration.
- **Size.** 552 added code lines, comments included, over the patch rules'
  target of 100: nine documented keyword types and the settings struct,
  twenty evaluators, twenty list entries in upstream's six-line form,
  nineteen atoms, the device's field and accessors, and the parse option
  with its check.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `registered-pseudo-elements`

- **Problem.** CSS Pseudo-Elements 4 lets a user agent style
  pseudo-elements of its own beyond the standard ones, and upstream's
  servo build has a fixed set. An embedder's `SelectorNames`
  (`selector-names-hook`) could admit another name only as
  `PseudoElement::Unmatched`, whose names all share one index: one rule
  bucket, so the rules of `::-x-a` reach `::-x-b`'s cascade, one
  restriction in `PseudoElementHooks`, and the serialization
  `::-internal-unmatched`.
- **Change.** `PseudoElement::Registered`, before `Unmatched`, holds a name
  the embedder registers, in ASCII lowercase without `::`, followed by its
  arguments in parentheses when it is functional; `PseudoElement::registered`
  builds one, and the embedder's `SelectorNames::pseudo_element` returns it.
  It serializes as held, cascades lazily, takes the user-action
  pseudo-classes after it (Selectors 4 section 3.6.3), and has one index
  (36; `PSEUDO_COUNT` 38), so `registered_name` (the name without its
  arguments) keys it apart: `PerPseudoElementMap` keeps each name's entry
  in a list of its own, so each name has its own rule bucket, and
  `PseudoElementHooks` keys a registered pseudo-element's restriction by
  its name. A functional one's bucket holds the rules of every argument, as
  `Highlight`'s does (`has_argument`, so the selector map matches the
  pseudo-element and the embedder's matching function tells the arguments
  apart). Basic's names register none, so nothing changes until an
  embedder does.
- **Spots.** `style/servo/selector_parser.rs` (the variant, its
  serialization, index, cascade type and state pseudo-classes,
  `has_argument`, `registered` and `registered_name`, `PSEUDO_COUNT`, and
  the tests); `style/selector_parser.rs` (`PerPseudoElementMap`'s entries
  by name); `style/device/pseudo_element_hooks.rs` (the restriction's key
  and its test).
- **Fork tests.** `registered_pseudo_elements_parse_serialize_and_cascade_lazily`,
  `registered_pseudo_elements_have_their_own_buckets` and
  `registered_pseudo_elements_have_their_own_restrictions`; the indices
  test `selector_names_hook_indices_stay_distinct` lists the variant. The
  fork's tests build no `TElement`, so the cascade is tested in Viper:
  `viper-style`'s crate-internal
  `cascade::document::stylo_pin_d_tests::registered_pseudo_elements_cascade_from_their_own_rules`
  (two registered names compute from their own rules, a third from none,
  and a restriction set for one name applies to it alone).
- **Viper proof.** That crate-internal test. Viper's STY-PSEUDO-HOOK-1
  registers a provider's names.
- **Size.** 119 added code lines, comments included, just over the patch
  rules' target of 100: the documented variant, its arms in the
  serialization, index and cascade type, the constructor and the key, the
  map's entries by name and the restriction's key.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Embedder control, so a candidate; a draft goes to the Viper
  owner first.

## Patch `servo-math-display`

- **Problem.** MathML Core section 2.1 adds `math` to `<display-inside>`:
  `display: math` (outside type `inline` when omitted) and `block math`.
  Upstream has the value in neither build, so a servo build dropped the
  declaration.
- **Change.** `DisplayInside::Math`, last in the enum and servo builds
  only, so no other value moves. `math` parses as an inside keyword, its
  default outside type is `inline`, `list-item` does not combine with it,
  `inline math` serializes as `math` and `block math` as itself (Typed OM
  refuses the two-keyword form, as for `block ruby`), and blockification
  gives `block math`. The style adjuster gives an element that is not a
  MathML element, a pseudo-element included, `block flow` for `block math`
  and `inline flow` for `inline math`, as section 2.1 asks, before
  blockification.
- **Spots.** `style/values/specified/box.rs` (the variant, its outside
  type, the keyword, the serialization, Typed OM and the test module, which
  shares `chrome-display-ruby`'s parse helper) and `style/style_adjuster.rs`
  (`adjust_for_math_display` and its call).
- **Fork tests.** `servo_math_display_parses_and_serializes`. The fork's
  tests build no `TElement`, so the adjuster is tested in Viper.
- **Viper proof.** `stylo_pin_e::servo_math_display_computes`: the values
  compute on MathML elements and become flow on HTML elements and
  pseudo-elements, under a grammar that admits them.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-math-fonts`

- **Problem.** MathML Core defines `math-depth` (section 3.2),
  `font-size: math` (section 3.3), `math-style` (section 3.4) and the
  `math` generic family (CSS Fonts 4 section 2.1.3). Upstream builds
  `math-depth` and `math-style` in servo builds behind its
  `layout.unimplemented` preference, which servo builds never set, and
  builds `FontSizeKeyword::Math` and `GenericFontFamily::Math` for its
  other build only, so a servo build dropped all four (an unquoted `math`
  in `font-family` was a family name).
- **Change.** The two preference lines go. `FontSizeKeyword::Math` and
  `GenericFontFamily::Math` (its parse condition true in servo builds) lose
  their gates. In the cascade, servo builds run
  `recompute_math_font_size_if_needed` too: when `font-size` is `math` and
  `math-depth` changed, the computed size is the parent's times
  `scale_factor_for_math_depth_change` (upstream's helper, moved out of
  the other build's body unchanged), with the inherited first available
  font's `scriptPercentScaleDown` and `scriptScriptPercentScaleDown` when
  the embedder's font metrics give them, else 0.71 per level; the used
  size is clamped to the device's minimum as any size that follows the
  default (`minimum-logical-font-size`), and `math` follows the default
  when the parent's size does. MathML Core has no script minimum size, so
  none applies. Laying out MathML, and which face `math` names, are the
  embedder's.
- **Spots.** `style/properties/longhands.toml` (`math-depth`,
  `math-style`), `style/properties/cascade.rs` (the servo function, its
  call and the shared helper), `style/values/specified/font.rs` (the
  keyword, `is_math`, `follows_default`), `style/values/computed/font.rs`
  (the generic family) and `style/properties/declaration_block.rs` (the
  test module; `servo_scrollbars_margin_trim_tests::declared` is shared).
- **Fork tests.** `servo_math_fonts_parse` and
  `servo_math_fonts_math_is_the_generic_family`.
- **Viper proof.** `stylo_pin_e::servo_math_fonts_compute` (`math-depth`
  and `math-style` inherit, `font-size: math` scales by 0.71 per level up
  and down).
- **Size.** 127 added code lines, comments included, over the patch rules'
  target of 100: 51 of them are upstream's scale-factor helper and its marker, moved out
  of the other build's function unchanged so that both builds share it.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-preserve-spaces`

- **Problem.** CSS Text 4 section 4.1 gives `white-space-collapse` the value
  `preserve-spaces`, which SVG 2's `xml:space` mapping uses. Upstream lists
  it as an extra value of its other build, so servo builds dropped it.
- **Change.** `preserve-spaces` joins the servo values, last as before, so
  the other build's enum is unchanged; the `-moz-pre-space` alias stays
  that build's. The `white-space` shorthand takes it through its
  longhand. Laying it out is the embedder's.
- **Spots.** `style/properties/longhands.toml` (`white-space-collapse`) and
  `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `servo_preserve_spaces_parse`.
- **Viper proof.** `stylo_pin_e::servo_preserve_spaces_computes`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-filter-url`

- **Problem.** Filter Effects 1 section 5 lets a filter list hold
  `<url>`, a reference to an SVG `filter` element. Upstream types it
  `Impossible` in servo builds (specified, computed and animated), so a
  `filter` or `backdrop-filter` holding `url()` was dropped at parse time,
  and its other functions with it.
- **Change.** The three filter types take servo's `SpecifiedUrl` and
  `ComputedUrl`, as the other build takes its own; `url()` parses in both
  builds. `Filter::to_computed_value_without_context` computes a servo URL
  with `CssUrl::to_computed_url`, upstream's `to_computed_value` body,
  which needs no context (servo resolves a URL when it parses it). Which
  element the URL names, and drawing it, are the embedder's.
- **Spots.** `style/values/specified/effects.rs`,
  `style/values/computed/effects.rs`, `style/values/animated/effects.rs`,
  `style/url/servo.rs` and `style/properties/declaration_block.rs` (the
  test module).
- **Fork tests.** `servo_filter_url_parses_and_computes`
  (`filter: url(#f) blur(2px)` computes to both functions, in order).
- **Viper proof.** `stylo_pin_e::servo_filter_url_computes`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `text-spacing-trim-longhand`

- **Problem.** CSS Text 4 section 8.5 defines `text-spacing-trim`
  (inherited, initial `normal`), which upstream does not have, so a servo
  build dropped its declarations.
- **Change.** A servo-build longhand (`engine = "servo"`; the other build
  would need its glue) of a new value, `TextSpacingTrim`
  (`values/specified/spacing_trim.rs`): `auto`, `trim-all`, or one keyword
  per controlled position (start: `trim-start`, `space-start`,
  `space-first`; adjacent pairs: `trim-adjacent`, `space-adjacent`; end:
  `allow-end`, `trim-end`, `space-end`), which is the computed value
  ("three keywords, one per controlled position"). It parses the Editor's
  Draft's grammar, `<spacing-trim> | auto` with `<spacing-trim>` any
  combination of the three groups, each once, or `trim-both`, `space-all`
  or `trim-all`, and `normal`, the initial value; omitted positions take
  `trim-start trim-adjacent allow-end`. It serializes the shortest form:
  `normal`, `space-all` and `trim-both` by name, otherwise the keywords
  that differ from the omitted positions' (`trim-start` when none does).
  The grammar is wider than some engines': a single `allow-end`, for one,
  is valid by the draft. Spacing punctuation is the embedder's.
- **Spots.** `style/values/specified/spacing_trim.rs` (new, with its test
  module), `style/values/specified/mod.rs`, `style/values/computed/mod.rs`,
  `style/properties/longhands.toml`, `style/properties/data.py` (the value
  is `Copy`) and `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `text_spacing_trim_parses_the_editors_draft_grammar` and
  `text_spacing_trim_longhand_parses_inherits_and_starts_normal`.
- **Viper proof.** `stylo_pin_e::text_spacing_trim_computes_and_inherits`.
- **Size.** 278 added code lines, comments included, over the patch rules'
  target of 100: a new value module (four documented types, each with
  upstream's derive list, the grammar's parser, the shortest-form
  serializer and the completion keywords) and the longhand's entry.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `unknown-properties`

- **Problem.** An embedder that does not yet implement a property the build
  parses had no way to leave it unknown for one document, as
  `unknown_media_features` does for media features: its declarations
  applied and supports conditions answered true.
- **Change.** `ParseOptions::unknown_properties` (default none) names the
  property names the parser leaves unknown, ASCII case-insensitively, by
  the declared name: `NonCustomPropertyId::allowed_in_ignoring_rule_type`
  refuses them, so a declaration of one is dropped wherever a block is
  parsed with the options, and a supports condition naming one is false.
  Another alias of the property, and a shorthand that sets it, are not
  affected. `ParseOptions::leaves_property_unknown` answers for one name.
- **Spots.** `style/stylesheets/parse_options.rs` (the field, its default,
  equality and debug output, the method and the test module, which shares
  `value_grammar_tests`' helpers) and `style/properties/properties.mako.rs`
  (the refusal).
- **Fork tests.** `unknown_properties_are_dropped_by_their_declared_name`.
- **Viper proof.** `stylo_pin_e::unknown_properties_under_basic`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Embedder control, so a candidate; a draft goes to the Viper
  owner first.

## Patch `math-font-size-specified`

- **Problem.** MathML Core section 4.5: "If the specified value
  `font-size` is `math`", the computed size is the inherited size times
  the scale factor of the change of `math-depth`. The cascade (servo's
  `recompute_math_font_size_if_needed` since `servo-math-fonts`, and the
  other build's) tested the computed size's keyword instead, and
  `font-size: inherit` copies the parent's size with its `math` keyword.
  So MathML Core Appendix A's accent rule, `mover[accent=true] >
  :nth-child(2) { font-size: inherit }` beside the scripts' `math-depth:
  add(1)`, gave the accent its parent's size times 0.71, where section 4.5
  keeps the parent's.
- **Change.** The cascade records, when it applies the element's
  `font-size` declaration (after `var()` substitution), whether it is
  `font-size: math` (`is_math_font_size`), and runs the math scaling only
  then. A size inherited by `inherit`, `unset` or by not being declared
  keeps the parent's value. Both builds share the call, so the other
  build follows the specification too.
- **Spots.** `style/properties/cascade.rs` (the `Cascade` field, its two
  constructors, `apply_one_longhand`, the `FontSize` arm of
  `did_apply_prioritary_property`, `is_math_font_size` and the test
  module).
- **Fork tests.** `math_font_size_specified_only_for_font_size_math`: the
  Appendix A script's `font-size: math` scales, the accent's `font-size:
  inherit` does not, nor do `unset`, `initial`, a keyword, a length,
  `smaller` or the `font` shorthand. These tests build no element, so
  the computed sizes are tested in Viper.
- **Viper proof.** `stylo_pin_f::math_font_size_specified_keeps_the_accent_size`
  (Appendix A's accent keeps its parent's 16px under a script's 11.36px).
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-fragment-urls`

- **Problem.** CSS Values 4 section 4.5.1: a `url()` whose value starts
  with `#` has the local url flag; it names an element of the current
  document whatever the base, and serializes as just the fragment. Servo
  builds resolve a URL when they parse it and computed only the resolved
  URL, so `url(#f)` in a sheet with a URL of its own computed to the
  sheet's URL with `#f` (another document), serialized that way, and
  `CssUrl::is_fragment` could not answer.
- **Change.** `CssUrl::is_fragment` answers from the original text, as the
  other build does. `CssUrl::to_computed_url` (so `to_computed_value`)
  gives such a URL `ComputedUrl::Fragment`, its original text: it
  serializes as written, `url("#f")`, two with the same text are equal
  whatever their sheets' bases, and `ComputedUrl::url` gives none for it,
  since only the current document resolves it. Every other URL computes
  and serializes as before. `servo-filter-url`'s fork test now expects
  `url(#f)` in that form.
- **Spots.** `style/url/servo.rs` (`is_fragment`, `to_computed_url`,
  `from_computed_value`, the variant, `url` and `to_css`) and
  `style/properties/declaration_block.rs` (the test module, and
  `servo_filter_url_parses_and_computes`' expectation).
- **Fork tests.** `servo_fragment_urls_keep_their_form`.
- **Viper proof.** `stylo_pin_f::servo_fragment_urls_compute_as_written`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `deprecated-system-colors`

- **Problem.** CSS Color 4's deprecated system colours (section 6.2.1, now
  its Appendix A, "Deprecated CSS System Colors") must each compute to the
  colour the section names. It maps `ThreeDHighlight` and
  `ThreeDLightShadow`, like `ThreeDDarkShadow` and `ThreeDShadow`, to
  `ButtonBorder`. Upstream's servo match gave those two `ButtonFace`, and
  `system-color-palette` moved the match unchanged into
  `SystemColors::get`, so an embedder's palette whose `ButtonFace` and
  `ButtonBorder` differ resolved them to the wrong colour.
- **Change.** `SystemColors::get` answers `ThreeDHighlight` and
  `ThreeDLightShadow` with `button_border`. The other 21 deprecated
  colours were checked against the section's table and keep their
  mapping.
- **Spots.** `style/device/system_colors.rs` (`get`, the expectation of
  `system_color_palette_is_the_embedders_per_scheme` for the two colours,
  and the new test).
- **Fork tests.** `deprecated_system_colors_map_as_css_color_4_says`: each
  of the 23 deprecated keywords, parsed by its name, takes the value of
  the colour the section names, in a table whose entries are distinct.
- **Viper proof.** `system_colors::deprecated_system_colors_follow_css_color_4`,
  which computes each deprecated keyword through Viper's cascade under a
  palette of distinct colours in both schemes.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `animation-underlying-value`

- **Problem.** CSS Animations 1 section 3: when a `0%` or `from` keyframe
  (or a `100%` or `to` one) is not specified, the user agent constructs it
  from the computed values of the animated properties, and Web Animations 1
  composites a keyframe effect over its underlying value: the result of the
  effects lower in the composite order, else the value without animations.
  Upstream's servo `maybe_start_animations` built the keyframes from
  `process_animations_for_style`'s `new_values`, the element's style
  cascaded with the animations level, and baked the missing keyframes (and
  the base of `add` and `accumulate`) from it. Each regeneration of the
  keyframes (a rule change's full restyle, an `animation-*` change) then
  took the animation's own current value: `@keyframes fade { to { opacity:
  0 } }` over 100 ms gave 0.25 at 50 ms after one rule insertion and 0.125
  after another. And since the values were baked once, a changed base
  value (a class change mid-animation) or an earlier animation on the same
  property never reached the implicit keyframe.
- **Change.** `process_animations_for_style` cascades the element's rule
  node without its animations and transitions levels
  (`RuleTree::remove_animation_rules`, the new `underlying_style`; a
  pseudo-element's inherits from its originating element's new primary
  style, as its own style does) whenever the element has or may start CSS
  animations, and passes that style to
  `update_animations_for_new_style` as the keyframes' base. A missing first
  or last keyframe value is the new `AnimationValueOrReference::Underlying`,
  filled in when the animation is sampled: the value an earlier animation
  put in the sample's map for the property (composite order), else the
  animation's `underlying_values`, each animating property's value in that
  style. `ElementAnimationSet::update_underlying_values` refreshes them on
  each restyle and marks the set dirty when one changed, so the element is
  cascaded again with them. Explicit keyframes, transitions and the
  animation events are unchanged; the base of an explicit keyframe's `add`
  or `accumulate` is the style without animations, still taken when the
  keyframes are built, and keyframe declarations resolve against that
  style (a keyframe's `2em` uses the font size without animations).
- **Spots.** `style/servo/animation.rs` (the `Underlying` variant, the
  keyframe lookup and the sampling of the first and last keyframes,
  `Animation`'s `animating_properties` and `underlying_values` with
  `underlying_value`, the helper `underlying_values`,
  `update_underlying_values` and `maybe_start_animations`) and
  `style/matching.rs` (`underlying_style` and its use in
  `process_animations_for_style`, which `process_animations_for_pseudo`
  gives the originating element's primary style).
- **Fork tests.** `servo::animation::underlying_value_tests`: an implicit
  `from` and an implicit `to` keyframe sampled from the element's
  underlying value and from an earlier animation's result, and a changed
  underlying value used from the next sample. Building and refreshing the
  keyframes needs a `TElement`, which the fork's tests do not build.
- **Viper proof.** The `underlying` tests of viper-style's `animation`
  test binary: a `to`-only and a `from`-only animation keeping their value
  through rule insertions, an implicit keyframe following a class change
  mid-animation, a `::before`'s implicit `font-size` inherited from its
  element, and a later animation's implicit keyframe taking an earlier
  one's result; each fails without the patch.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `selectors-element-backed-after`

- **Problem.** CSS Pseudo-Elements 4 section 5: "All pseudo-classes and
  pseudo-elements are syntactically allowed after an element-backed
  pseudo-element ... just as if the pseudo-element were a type selector",
  though the structural pseudo-classes, `:has()`, `:scope` and `:host`
  never match there; CSS Shadow Parts 1 says the same of `::part()`.
  `selectors-after-pseudo-element-hook` asked the parser what may follow a
  pseudo-element only when it was not element-backed. After an
  element-backed one (servo's `::details-content`) upstream's state flags
  decided alone, and since `::details-content` accepts no state
  pseudo-classes they refused every pseudo-class after it: an embedder's
  hook could not allow `::details-content:hover` or `:open`.
- **Change.** `parse_compound_selector` sets `CHECK_AFTER_PSEUDO_ELEMENT`
  after every pseudo-element that does not follow `::slotted()`, so the
  parser's `valid_after_pseudo_element` is asked after an element-backed
  one too. Its default is now the free function
  `default_valid_after_pseudo_element` (a parser that answers some
  pseudo-elements itself keeps it for the others): upstream's rule, and
  after an element-backed pseudo-element `valid_after_element_backed`,
  CSS's rule, any pseudo-class that is not tree-structural (the
  `NonTSPseudoClass` ones), as upstream allows after `::part()`. servo's
  parser asks the embedder's `SelectorNames::valid_after` as before, and
  without an answer takes the same rule after an element-backed one.
  `::part()` and `::slotted()` keep their own rules; a pseudo-element
  after the element-backed one is unchanged.
- **Spots.** `selectors/parser.rs` (the flag's use, the default hook and
  its two functions, the test parser's switch and the test),
  `style/servo/selector_parser.rs` (the fallback) and
  `style/stylesheets/parse_options.rs` (the hook's documentation and its
  test).
- **Fork tests.** `after_element_backed_pseudo_element_asks_the_parser`
  (the default rule after `::details-content`, structural pseudo-classes
  refused, the parser's own names after it, and a parser that refuses
  everything there followed) and
  `selector_names_hook_decides_after_element_backed` (servo's parser with
  no hook, a hook without an answer and a hook that allows `:hover`
  alone).
- **Viper proof.** `stylo_pin_h::element_backed_pseudo_elements_ask_the_hook`:
  a provider's hook allowing `:hover`, `:focus` and `:open` after
  `::details-content`, and one refusing them, followed in stylesheets and
  the DOM selector APIs; Viper's Basic answers CSS's rule.
- **Commands.** `cargo test -p selectors --lib` and
  `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `orphans-widows-longhands`

- **Problem.** CSS Fragmentation 3 section 4.4 defines `orphans` and
  `widows`: inherited, `<integer [1,∞]>`, initial value 2, the fewest line
  boxes a break between lines leaves before and after it in a block
  container. Neither upstream build has them (they were only counted as
  unknown properties), so their declarations were dropped and a
  paginating layout had only the initial value.
- **Change.** Two longhands of the `inherited_text` struct, built in servo
  builds (`engine = "servo"`), of type `PositiveInteger`, initial 2,
  animated as integers; both leave `COUNTED_UNKNOWN_PROPERTIES`, whose
  names may not also be properties, and `GreaterThanOrEqualToOne`
  derives `ToTyped`, the typed value every longhand's value has.
- **Spots.** `style/properties/longhands.toml`,
  `style/properties/counted_unknown_properties.py`,
  `style/values/generics/mod.rs` and
  `style/properties/declaration_block.rs` (the test).
- **Fork tests.** `orphans_and_widows_parse_inherit_and_start_at_two`:
  positive integers and `inherit` parse, 0, negative, fractional and
  keyword values do not, both start at 2 and are inherited.
- **Viper proof.** `stylo_pin_h::orphans_and_widows_compute_and_inherit`
  (`DocumentStyle::line_breaks`, which viper-layout's pagination reads).
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-standard-keywords`

- **Problem.** Three properties had standard values in upstream's other
  build only, so servo builds dropped a declaration holding one:
  `background-attachment: local` (CSS Backgrounds 3 section 2.5),
  `font-variant-caps`' `all-small-caps`, `petite-caps`,
  `all-petite-caps`, `unicase` and `titling-caps` (CSS Fonts 4 section
  6.6), and `writing-mode`'s `sideways-rl` and `sideways-lr` (CSS Writing
  Modes 4 section 3.1).
- **Change.** The keywords join each property's values in every build,
  and `WritingModeProperty`'s two sideways variants and their arms in
  `WritingMode::new` lose their build gate, keeping the flags they had
  (`WRITING_MODE_SIDEWAYS_RL` and `_LR`, inline-reversed by direction).
- **Spots.** `style/properties/longhands.toml`, `style/logical_geometry.rs`
  and `style/properties/declaration_block.rs` (the test).
- **Fork tests.** `servo_standard_keywords_parse`: each value parses and
  serializes as written; a misspelt one does not.
- **Viper proof.** `stylo_pin_h::servo_standard_keywords_compute`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-justify-items-legacy`

- **Problem.** CSS Box Alignment 3 section 7.1: a bare `legacy`
  `justify-items` (its initial value) "computes to the inherited value" when
  that value includes `legacy`, and to `normal` otherwise. Upstream
  computes it to `normal` and fixes it up in the style adjuster
  (`adjust_for_justify_items`), and restyles the children of an element
  whose `legacy` value changes (`need_to_unconditionally_recascade_for_reset_change`),
  both for its other build only, so in servo builds a grid's
  `justify-items: legacy center` never reached its descendants.
- **Change.** Both run in every build. servo's style struct has no setter
  of the computed half alone, so the adjuster sets the whole value, the
  parent's computed value with the specified `legacy` kept, as the
  other build's setter does.
- **Spots.** `style/style_adjuster.rs`, `style/matching.rs` and
  `style/properties/declaration_block.rs` (the test).
- **Fork tests.** `justify_items_legacy_parses_and_starts_normal`; the
  fork's tests build no element, so the adjuster is tested in Viper.
- **Viper proof.** `stylo_pin_h::servo_justify_items_legacy_takes_the_inherited_value`:
  `legacy center` and `legacy right` inherited down the tree, and `normal`
  under `start`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `script-animations`

- **Problem.** Web Animations 1's `Element.animate()` and the
  `KeyframeEffect` constructor make keyframe animations that no
  `animation-name` entry owns, cascaded at the animations origin after the
  CSS animations (section 5.4.2's composite order), and `cancel()` removes
  a CSS animation's effect, which its entry does not start again while it
  stays in the list (CSS Animations 2 section 4.2). Upstream's servo model
  holds only the animations an element's style starts: an embedder cannot
  add one, since a `KeyframesAnimation` becomes an animation's computed
  steps only inside the traversal, with the element's style resolver; the
  traversal's recascade reads the document's set alone, so values kept
  outside it are lost; and a cancelled animation that leaves the set is
  started again by the next restyle.
- **Change.** `Animation` has `script`, the embedder's id of an animation
  script made (`None` for a CSS animation), and `script_cancelled`.
  `ElementAnimationSet::script_keyframes` is a queue of `ScriptKeyframes`:
  a `KeyframesAnimation` (from `KeyframesAnimation::from_keyframes`), the
  timing function and composite operation of a keyframe that declares
  none, and a new animation's duration, delay, iteration count, direction
  and fill mode. `process_animations_for_style` computes the style without
  animations when the queue is not empty and calls
  `start_script_animations`, which turns each entry into an animation
  started at the document time (`Animation::for_script`, a negative delay
  moving it to its iteration) with its keyframes resolved as a CSS
  animation's are, or, when the set has a live animation of that id, into
  its new steps, its timing kept (`setKeyframes()`). A script animation is
  pushed after the set's animations, so it composites after them.
  `maybe_start_animations` matches no entry with a script animation and
  does not update a script-cancelled one, and `is_cancelled_in_new_style`
  never cancels a script animation; a script-cancelled animation gives no
  value. When its entry leaves `animation-name` it is cancelled as before,
  and a later entry starts a new one.
- **Spots.** `style/servo/animation.rs` (the two fields of `Animation`,
  `for_script`, `is_cancelled_in_new_style`,
  `get_property_declaration_at_time`, `ScriptKeyframes`,
  `script_keyframes`, `start_script_animations` and
  `maybe_start_animations`) and `style/matching.rs`
  (`process_animations_for_style`).
- **Fork tests.** `servo::animation::script_animation_tests`: a script
  animation starts with its timing, a negative delay starts one in a later
  iteration, and a script-cancelled animation gives no value. Starting one
  in a restyle needs a `TElement`, which the fork's tests do not build.
- **Viper proof.** viper-style's
  `animation::api::tests::fork::script_keyframes_run_from_the_next_restyle`
  (keyframes queued for an element run from its next restyle, filling
  forwards) and
  `a_css_animation_script_cancelled_gives_no_value_and_is_not_restarted`
  (a changed `animation-duration` neither updates nor restarts it). Viper
  S4-STY-8b2 (#1771) makes and cancels animations through them; until
  then nothing else uses them and every Viper suite is unchanged.
- **Size.** 162 code lines, above the patch rules' target of 100: an
  animation's 18 fields are written once for a script animation, and its
  keyframes are resolved and swapped in by `setKeyframes()`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** A generic hook, so a candidate; a draft goes to the Viper
  owner first.

## Patch `animation-zero-duration`

- **Problem.** CSS Animations 1 runs an animation whose
  `animation-duration` is 0s, and Web Animations 1 section 4.6 gives its
  effect an active duration of 0: in its before phase during a positive
  delay, in its after phase from its start (section 4.6.9), so it
  dispatches `animationstart` and `animationend` and
  `animation-fill-mode` applies its first or last keyframe. Upstream's
  servo `maybe_start_animations` skipped a 0s entry, and
  `is_cancelled_in_new_style` cancelled a running animation whose
  duration became 0, since its progress, the time since its start divided
  by its duration, was undefined.
- **Change.** Both keep a 0s animation. `progress_at` gives the progress
  each spot computed: for a 0s duration negative infinity before the
  start and positive infinity from it on. `maybe_start_animations`,
  `has_ended`, `update_from_other`, `get_property_declaration_at_time` and
  `for_script` use it, and `iterate_by` iterates no further than the last
  iteration for an infinite or undefined count, so a finite animation
  ends on its last iteration in that iteration's direction. `has_ended`
  judges a pending animation by its time, as a running one (both are
  sampled at the time since their start): upstream never ended a pending
  one, so a 0s animation in the restyle that starts it sampled its last
  keyframe whatever its fill. A 0s animation ends at its start whatever
  iterations remain (an infinite count, or a delayed one still on its
  first iteration would otherwise fill its last keyframe whatever its fill
  mode), and `iterate_if_necessary` moves a running one to its last
  iteration at its start, so `alternate` ends on the right keyframe. A
  paused 0s animation's `Paused` value is its time since its start
  (`paused_at`; `paused_progress` gives its infinite progress), where
  upstream's progress times a 0s duration would make the resumed start
  undefined; a resume then starts it after the rest of its delay. A
  duration changed while paused keeps the paused value as upstream does.
- **Spots.** `style/servo/animation.rs` only.
- **Fork tests.** `servo::animation::zero_duration_tests`: the progress
  at the start, before it and of a nonzero duration; the end keyframe
  filled forwards from the start and none without a forwards fill; the
  first keyframe filled backwards before the start; and an infinite
  progress iterating a three-iteration animation to its last iteration
  and an infinite one not at all; a pending 0s animation ended at its
  start, with no value without a forwards fill; an infinite or delayed
  multi-iteration 0s animation ended at its start; a delayed alternate
  one moved to its last, reversed iteration at its start; and a paused
  one keeping the rest of its delay through a resume.
- **Viper proof.** The nine `zero-duration` cases of viper-style's
  `css_animation_cases`: a 0s animation's events and value, filled
  forwards after three iterations, alternating, delayed with both fills,
  a running animation's duration changed to 0s, an infinite one, a
  delayed one of three iterations, a delayed alternating one filled
  forwards, and a delayed one paused and resumed.
- **Size.** 103 code lines, about the patch rules' target of 100: the
  paused value of a 0s animation is read and written at six spots.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `property-animation-timing-function`

- **Problem.** CSS Transitions 2 section 6.1 gives a transition's effect
  the transition's timing function as its easing, which Web Animations 1's
  `getTiming()` reports and `getComputedTiming()`'s progress follows, but
  `PropertyAnimation` kept its timing function private.
- **Change.** `PropertyAnimation::timing_function` returns it.
- **Spots.** `style/servo/animation.rs` only.
- **Fork tests.** `servo::animation::timing_function_tests`.
- **Viper proof.** viper-style's
  `animation::api::tests::fork::a_transition_gives_its_timing_function`;
  Viper S4-STY-8b2 (#1771) reports it as the transition effect's easing.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** A generic accessor, so a candidate; a draft goes to the
  Viper owner first.

## Patch `servo-appearance`

- **Problem.** CSS UI 4 section 5.2 defines `appearance` for every user
  agent (`none`, `auto`, the compatibility keywords that behave as `auto`,
  `textfield` and `menulist-button`), with `-webkit-appearance` its legacy
  alias (section 5.2.1). Upstream builds the longhand in servo builds but
  behind its `layout.unimplemented` preference, which servo builds never
  set, so a servo build's parser dropped every declaration of it and
  every element computed `none`: an author's `appearance: none` could not
  turn a checkbox into an ordinary box, and an embedder's user-agent sheet
  could not give the form controls `auto`. Setting the preference instead
  would also enable some fifty other properties it gates.
- **Change.** The `servo_pref` line of `appearance` goes (its prefixed
  alias takes the longhand's gate); nothing else changes. The values parse
  as upstream's: `base` and `base-select` stay behind their own
  preferences, and the internal values parse in chrome rules alone. The
  longhand keeps upstream's `affects = "paint"`; laying out and painting
  a widget by it are the embedder's.
- **Spots.** `style/properties/longhands.toml` (the entry, with the reason
  in full) and `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `servo_appearance_parses_its_standard_values` (the
  values it parses, case-insensitively, and refuses, and its initial
  value) and `servo_appearance_takes_its_webkit_alias` (`-webkit-appearance`
  declares `appearance`; `-moz-appearance` stays the other build's).
- **Viper proof.** `style_appearance::appearance_computes_from_the_ua_sheet_and_authors`:
  Viper's user-agent sheet gives the form controls `auto` and the hidden,
  file and image inputs `none`, and authors' values, through either name,
  compute over it.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-device-posture`

- **Problem.** The Device Posture API section 5 defines the
  `device-posture` media feature, a discrete feature with the values
  `continuous` and `folded`, the device's posture. Upstream's servo media
  feature list lacks it (upstream's gecko build has none either), so a
  query on it parsed as `<general-enclosed>` and was unknown, never
  matching.
- **Change.** `servo/remaining_media_features.rs` gains the keyword type
  `DevicePosture`, the field `RemainingMediaFeatures::device_posture`
  (default `continuous`, a device without a fold) and its evaluator: a
  value matches the device's posture, and in a boolean context the feature
  matches for both postures, as the specification's two values are both
  true. `device-posture` joins `REMAINING_MEDIA_FEATURES`, so
  `ParseOptions::default()` still leaves it unknown and the default
  options parse media queries as upstream does. The servo list gains its
  entry (not a range feature: a `min-` or `max-` prefix is
  `<general-enclosed>`) and `stylo_atoms` its atom.
- **Spots.** `style/servo/remaining_media_features.rs` (the type, the
  field, its default, the evaluator, the list of unknown features and the
  tests), `style/servo/media_features.rs` (the entry and the list's
  length) and `stylo_atoms/static_atoms.txt`.
- **Fork tests.** `servo_device_posture_evaluates` (each posture's
  answers, in a boolean context and negated too, a value parsed
  case-insensitively, another value, a number and a prefix as
  `<general-enclosed>`, and the feature unknown when the parse options
  name it); `servo_remaining_media_features_evaluate` sets it folded, and
  `servo_remaining_media_features_default_to_unknown` covers it through
  the list.
- **Viper proof.** `stylo_pin_j::servo_device_posture_takes_the_config`:
  Viper hands the device its configuration's posture, so
  `(device-posture: continuous)` matches by default and
  `(device-posture: folded)` under a folded posture, in `matchMedia`'s
  lists and in `@media` rules, and a change of posture restyles.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `content-alt-counters`

- **Problem.** CSS Generated Content 3 section 1.1 gives `content` an
  alternative text after a `/`: `[ <string> | <counter> | <attr()> ]+`,
  which accessible names read in place of the visible content. Upstream's
  parser refused `counter()` and `counters()` past the `/` (its comment:
  likely non-trivial, and no other engine took them then), so a
  declaration such as `content: "" / counter(n)` was invalid as a whole
  and its `::before` generated no box.
- **Change.** The two guards on `counter()` and `counters()` go, so they
  parse after the `/` as before it, with their separator and counter
  style; the computed value keeps them past `alt_start`, unresolved, as it
  keeps the visible ones. Nothing else changes: images and quotes are
  still refused after the `/`, an empty alternative or a second `/` still
  invalid. Resolving the counters is the embedder's (Viper's counter walk).
- **Spots.** `style/values/specified/counters.rs` (the guards, the reason
  in full, and the test module).
- **Fork tests.** `content_alt_counters_parse_after_the_slash` (each
  function with and without a style, case-insensitive, serialized as
  written, and the item kept past `alt_start`) and
  `content_alt_counters_keep_the_other_refusals` (an empty visible part,
  a function without its arguments, a second `/`, a quote, an image, a
  gradient and another function after the `/`).
- **Viper proof.** `content_alt_counters::content_alt_counters_resolve_in_the_alternative_text`:
  a `::before` with `content: "" / counter(n)` generates its box, and
  Viper's counter walk gives its alternative text the counter's value;
  `counters()` takes its separator and style.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-reset-only-difference`

- **Problem.** `ServoRestyleDamage::compute_style_difference` set
  `reset_only = !any_style_changed`, under upstream's "FIXME(emilio):
  Differentiate between reset and inherited properties here, and set
  `reset_only` appropriately so the optimization to skip the cascade in
  those cases applies". Every change of an element, a `margin-left` or a
  `transform` too, gave each child `RECASCADE_SELF`; a `display: none`
  child that is recascaded gets `clear_descendant_data`, so its whole
  subtree was styled again.
- **Change.** `ComputedValues::inherits_equal` (servo builds) holds when
  the writing mode, the effective zoom, the inherited flags, every
  inherited style struct (by pointer or by value) and the visited styles
  are equal; a change is reset only when it holds. The inherited custom
  properties are compared after it as before (a change clears
  `reset_only`), and registered non-inherited ones count as reset. A reset
  only change sends `RECASCADE_SELF_IF_INHERIT_RESET_STYLE`, which still
  reaches a child that inherits a reset property explicitly, and
  `need_to_unconditionally_recascade_for_reset_change` still recascades for
  `display` and the other cases it names.
- **Spots.** `style/servo/restyle_damage.rs` (the decision and the reason
  in full), `style/properties/properties.mako.rs` (`inherits_equal`).
- **Fork tests.** None: a style difference needs styles a cascade makes,
  which the Viper proofs give.
- **Viper proof.** `reset_only::a_reset_only_change_recascades_no_child`
  and the equality tests beside it (an explicit `inherit`, `var()`,
  writing mode, zoom, `display` to and from `none`, a visited link,
  `::before` and `::after`, a class change, an inherited flag).
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `named-container-requery`

- **Problem.** A change of an element's `container-name` sends its
  children `RESTYLE_IF_AFFECTED_BY_NAMED_STYLE_CONTAINER`, which re-matches
  only styles flagged `DEPENDS_ON_CONTAINER_STYLE_QUERY`
  (`needs_to_match_self`). A container condition marked that flag only
  for `style()` queries, so a name-only condition (`@container card`) or a
  named size one below the renamed element, past its children, kept its
  old match.
- **Change.** A condition that names its container marks the flag too, in
  `ContainerCondition::matches`; an unnamed condition is unchanged.
- **Spots.** `style/stylesheets/container_rule.rs`.
- **Fork tests.** None: the match needs a cascade, which the Viper proof
  gives.
- **Viper proof.**
  `container_names::a_renamed_container_re_matches_its_grandchildren`;
  STYLO-CONTAINER-NAME-RESTYLE-1 adds the equality tests.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `position-visibility-anchor-keywords`

- **Problem.** CSS Anchor Positioning 1 section 6.6 gives
  `position-visibility` the grammar
  `always | [ anchor-valid || anchor-visible || no-overflow ]` with the
  initial value `anchor-visible`; the draft renamed the earlier
  `anchors-valid` and `anchors-visible`, and lets a user agent recognize
  them as legacy value aliases (CSS Cascade 5's parse-time aliases, which
  serialize as the new name). Upstream still spells only the old names,
  so `position-visibility: anchor-visible` was invalid and the initial
  value serialized as `anchors-visible`.
- **Change.** The flags take the new names (`ANCHOR_VALID`,
  `ANCHOR_VISIBLE`), so the derived serialization writes them, in the
  grammar's order. `Parse` is written out instead of derived: `always`
  alone, or the other keywords once each in any order, ASCII
  case-insensitively, with `anchors-visible` parsed as the
  `anchor-visible` flag (so writing both is a repeat and invalid).
  `anchors-valid` is not taken: the alias is optional. The computed value
  is the specified one, as before.
- **Spots.** `style/values/specified/position.rs` (the flags and the
  parser, the reason in full), `style/properties/longhands.toml` (the
  initial value's flag) and `style/properties/declaration_block.rs` (the
  test module).
- **Fork tests.** `position_visibility_parses_the_anchor_keywords` (each
  keyword, case-insensitive, the combinations in the grammar's order, the
  alias and the initial value) and `position_visibility_refuses_the_rest`
  (`anchors-valid`, repeats, the alias beside its keyword, `always` with
  another keyword, a comma, an unknown keyword, `auto`, `none` and
  `normal`).
- **Viper proof.**
  `position_visibility::position_visibility_takes_the_anchor_keywords`:
  the specified and computed values, through a sheet and the style
  attribute, and `CSS.supports`' answer.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `animation-sample-replacements`

- **Problem.** Gecko samples animations in an animation-only traversal:
  the animation replacement hints (`RESTYLE_CSS_ANIMATIONS`,
  `RESTYLE_CSS_TRANSITIONS`) replace the element's animation levels in its
  rule node, and one cascade gives the new values. A servo build has no
  such traversal, and upstream asserted (`restyle_kind`, `recalc_style_at`,
  `RestyleHint::propagate`) that those hints never reach a normal one, whose
  `replace_rules_internal` replaced only the style attribute. An embedder
  that moved only the timeline could restyle an animated element by
  matching it again or by recascading it from its last rules, whose
  animation levels hold the last time's values; the servo
  `process_animations` then cascaded the element's underlying style (the
  style without the animation levels, `animation-underlying-value`) and, as
  every set is marked changed before the traversal, the style again with the
  set's values at now. Three cascades, of which the last alone gives the
  result, cost an animation-only sample of 24 elements about 0.4 ms on a
  measured page.
- **Change.** In a servo build's normal traversal the animation
  replacement hints give `CascadeWithReplacements`, and
  `replace_rules_internal` replaces the transitions and animations levels
  with the set's declarations at the context's time
  (`DocumentAnimationSet::get_all_declarations`), as `process_animations`
  does when it recascades; `RestyleHint::propagate` drops those hints, which
  concern the element alone. `finish_restyle` passes `process_animations`
  whether the element's hint held nothing but animation hints
  (`levels_replaced`): then no other rule and no parent's style changed, so
  `process_animations_for_style` cascades no underlying style (the
  recorded underlying values hold) when it starts no animation and runs no
  queued script keyframes, and clears the set's changed mark before its
  updates, so that only a change of the set it makes (a transition started
  or cancelled) cascades the style again. A pseudo-element's levels are
  replaced as before, whatever the restyle replaced.
- **Spots.** `style/matching.rs` (the replacement, the flag and the
  shortcut, the reason in full), `style/data.rs`, `style/traversal.rs` and
  `style/invalidation/element/restyle_hints.rs` (the servo exceptions of the
  three assertions).
- **Fork tests.** None: a restyle needs a `TElement` and a document, which
  the Viper proofs give.
- **Viper proof.**
  `sample_tests::each_sampled_case_computes_what_a_restyle_from_scratch_does_without_matching`
  (a keyframe animation, a running transition, both on one element,
  `animation-composition`, an inherited animated property: each sample
  equal to a restyle from scratch), with the other sample tests beside it and
  the animation suites.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `background-clip-text-border-area`

- **Problem.** CSS Backgrounds 4 section 2.8 gives `background-clip` the
  grammar `<bg-clip>#` with `<bg-clip> = <visual-box> | [ border-area ||
  text ]`. Upstream's `BackgroundClip` had `text` in its other build only,
  `border-area` behind `layout.css.background-clip.border-area.enabled`,
  off in servo builds, and no value for the two together (its "TODO: text
  and border-area are supposed to combine"), so a servo build dropped the
  declaration. Section 2.12 also has the `background` shorthand set
  `background-origin` to `border-box` when a layer gives a value valid
  only in `background-clip` and no box.
- **Change.** `Text` is a value of every build, and the preference is on.
  A new `BorderAreaText` holds the two together: `parse_for_background`
  reads `text` or `border-area` and then, once, the other keyword, in
  either order, and the value serializes as `border-area text` (WPT's
  `css-backgrounds/parsing/background-clip-valid.html`); the derived
  parser never takes it as one identifier, and it has no typed form. A
  repeat, a third keyword or a box beside either keyword leaves input
  unparsed, so the declaration is refused. `is_clip_only` names the three
  values, and the shorthand gives such a layer the origin `border-box`
  when it names no box (WPT's `background-valid.html`). The three are
  valid for `background-clip` only, so `mask-clip` (unparsed in servo
  builds) would refuse them.
- **Spots.** `style/values/specified/background.rs` (the values, the pair's
  parse and `is_clip_only`), `style/properties/shorthands.rs` (the origin),
  `stylo_static_prefs/preferences.toml` (the preference) and
  `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `background_clip_text_border_area_parse` (each keyword,
  case-insensitive, the pair in either order, lists, under the property
  and its alias), `background_clip_refuses_other_combinations` (repeats,
  a third keyword, a box beside a keyword, an escaped single identifier)
  and `background_shorthand_takes_the_clip_only_values` (the
  origin and clip each layer gets, with and without a box, and the
  shorthand serialized again).
- **Viper proof.**
  `background_clip::background_clip_text_and_border_area_compute`: the
  specified and computed values through a sheet, the style attribute and a
  declaration block, under the property and its alias, with
  `CSS.supports`' answers.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `keep-equal-style`

- **Problem.** `finish_restyle` stored each restyle's new styles, a new
  `Arc` even when every value was the old one's: an attribute or sheet
  change that a selector reads restyles elements whose rules and values do
  not change. The children then inherit the new `Arc`s, and each child's
  `compute_style_difference` finds its custom properties in new maps, so it
  compares them by value; with many custom properties on the root, that is
  most of such a restyle's time. An embedder's identity of styles never
  held across a restyle that changed nothing.
- **Change.** `ComputedValues::same_values` (servo builds) holds when two
  styles are for the same pseudo-element, or none, and have the same rule
  node (by identity, checked first; required, since the kept style's rules
  are what later cascade-only restyles, the animation levels' replacement
  and `lookup_by_rules` cascade from, so equal values through other rules
  take the new style), the same flags, writing mode and effective zoom,
  every style struct equal (by pointer or by value), the same custom
  properties and `attr()` references, and visited styles that are the same
  by this rule. The struct list is the template's own, and the other fields
  are compared through destructurings that name every field, so a field
  added later fails to build until it is compared. Below those fields,
  equality is each value's own `PartialEq`, the one the style difference
  uses: a struct's derived one, `Font`'s over its longhands and hash, a
  custom property's text (its URL data only serves to uncompute registered
  values; `var()` re-parses with the using declaration's). `finish_restyle`
  puts back the old primary style, and each old eager pseudo-element style,
  whose new style has the same values (`keep_equal_styles`), before the
  damage is computed and before the children cascade: the damage is then
  found by pointer, and the children inherit the old `Arc`s. A style with
  any value changed is stored as before; single equal structs inside a
  changed style are not kept.
- **Spots.** `style/matching.rs` (`keep_equal_styles`, its call in
  `finish_restyle`), `style/properties/properties.mako.rs`
  (`same_values`).
- **Fork tests.** None: equal styles need a cascade, which the Viper proofs
  give.
- **Viper proof.**
  `equal_styles::a_restyle_that_changes_nothing_keeps_every_style` and the
  tests beside it: a repeated restyle that changes nothing, equal values
  through another rule (a new `Arc` with the new rule node), and a new
  `Arc` for an inherited struct, a reset struct, an inherited and a
  registered non-inherited custom property, a change through the parent
  alone and a flag-only change.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `keep-old-style`

- **Problem.** Every restyle of an element cascaded it again, also when
  matching gave its old rule node and nothing else it read had changed: a
  sheet change or a mutation hints many elements whose rules and values stay
  as they were, and Stylo's rule cache refuses the styles that substitute
  `var()` in a reset property, which on pages styled through custom
  properties is most of them. The new style then had the old one's values
  (`keep-equal-style` put the old `Arc` back), but only after a whole
  cascade.
- **Change.** `keep_old_style::OldStyles::to_keep`, asked by the
  traversal's rematching restyle (`compute_style`'s `MatchAndCascade`),
  gives the resolver the element's old styles when the embedder's switch
  is on, the element has an old primary style, its hint asks for no
  cascade without a rematch (`needs_to_recascade_self`, which covers the
  root's font for `rem` and the parent's inherit-reset change) and no rule
  replacement, and neither the parent nor the layout parent that
  `with_default_parent_styles` reads, nor an element between them, replaced
  its primary style in this
  traversal (`ElementDataFlags::PRIMARY_REPLACED`: `recalc_style_at`
  clears it on every visit, `finish_restyle` sets it after
  `keep-equal-style` when the stored primary `Arc` is new, and a parent's
  visit precedes its children's: in the sequential traversal by its order,
  and in the parallel one because a child is queued only by its parent's
  `note_children`, after the parent's `finish_restyle`, the spawn ordering
  that write before the child's read). The resolver
  then keeps the old primary style instead of cascading when
  `keep_old_style::keeps` holds: the same rule node and visited rules, no
  included cascade flags (`@starting-style`), the same matching flags, and
  an old style that read no font metrics, container size, tree-counting
  function or `attr()`. An eager pseudo-element keeps its old style under
  the same conditions once the primary style was kept. A kept primary style
  keeps the element's `PRIMARY_STYLE_REUSED_VIA_RULE_NODE`
  (`OldStyles::reused_via_rule_node`): a style reused through another
  element's rule node stays marked so, and the sharing cache, which reads
  the flag, keeps refusing cousins whose parents hold one style `Arc` but
  other classes or ids (`sharing::checks::parents_allow_sharing`). Until
  Viper's STYLE-INCREMENTAL-STALE-1 the kept style cleared it, and such
  cousins shared each other's ancestor-dependent matches after an
  incremental restyle. Other style kinds
  never ask: after-change and `@starting-style` cascades, position-try
  fallbacks, lazy pseudo-elements and styles computed on demand. A
  thread-local count (`take_kept`) gives the embedder the number kept. The
  checked mode (every build with debug assertions, and the feature
  `keep-old-style-checked`) cascades each kept style anyway and requires
  `same_values`, but for the flags a rule cache hit copies
  (`rule_cache_copied_flags`, which `try_to_use_cached_reset_properties`
  reads too: a style holds them or not as the element that filled the cache
  entry decides, so two cascades of one element in two traversals may
  differ there, each an over-approximation). It also requires that the
  parents the element's last restyle stored the style with
  (`record_element` in `finish_restyle`, per element and style slot, as
  elements share style `Arc`s through the sharing cache, each with its own
  parents) be the cascade's own, or ones whose change sends no child a
  recascade. For a layout parent that is one with the same answer to
  whether its `display` is a flex or grid container and the same
  `writing-mode` (`layout_parent_reads_equal`), all a cascade reads of it:
  below a `display: contents` parent with its own inherited values, any
  other change of it reaches no child, and comparing it as a parent failed
  on right styles (Viper #7376). For a parent it is
  `children_follow_without_recascade` (the same flags a child
  may inherit and zoom, `servo-reset-only-difference`'s `inherits_equal`
  with the same inherited custom properties, and no unconditional
  recascade, `need_to_unconditionally_recascade_for_reset_change`), a
  style that inherits a reset property included (a judged corpus keeps
  such styles under a reset-only parent change, all equal to a fresh
  cascade, and a child at `inherit` follows its parent's reset property on
  every restyle in Viper's tests on main; the values are checked fresh on
  every keep). It counts each outcome (`counts`), and with
  `STYLO_KEEP_OLD_STYLE_LOG` set prints a mismatch instead of panicking.
  Every build with debug assertions runs it, so every debug consumer does
  (an embedder's debug tests, its other crates' and its fuzz targets,
  which build with debug assertions by default): each restyle then takes a
  process-wide lock to record its element's styles, and a mismatch panics.
- **The elements between the parents.** Below a `display: contents` parent
  the layout parent is further out, and each element between is
  `display: contents` too. When one of them moves, as a slot does in a
  component that passes its content on, it is styled as new, while the
  parent's style may stay equal and the new layout parent's own style did
  not change. `parents_replaced` asked those two alone until Viper #7972, so
  the element kept a `display` cascaded against its old layout parent: an
  inline box stayed `inline-block` in a box of its own `writing-mode`, or
  `inline` in one of another. It now asks each element from the parent up to
  the layout parent, the path `layout_parent` walks. A flex or grid
  container was right before: `DISPLAY_CONTENTS_IN_ITEM_CONTAINER` makes the
  parent's style differ.
- **Spots.** `style/keep_old_style.rs` (new), `style/style_resolver.rs`
  (`keep_old_styles`, `kept_primary`, `kept_pseudo` and their calls in
  `cascade_primary_style` and `resolve_pseudo_style`), `style/traversal.rs`
  (`recalc_style_at`, `compute_style`), `style/matching.rs`
  (`finish_restyle`), `style/data.rs` (`PRIMARY_REPLACED`,
  `needs_to_recascade_self` crate-visible), `style/context.rs`
  (`StyleSystemOptions::keep_old_styles`), `style/lib.rs`,
  `style/properties/cascade.rs` (`rule_cache_copied_flags`, upstream's
  `bits_to_copy` list as a function), `style/Cargo.toml` (the feature).
- **Fork tests.** None: a kept style needs a restyle over a DOM, which the
  Viper proofs give; every Viper test runs in the checked mode.
- **Viper proof.** `keep_old_style::a_rematch_to_the_same_rules_keeps_the_style`
  and the tests beside it, one per input: a CSSOM write to a rule's
  declarations (the switch), `::before`, the root's font size under `rem`,
  new font metrics under `ex`, a resized container under `cqw`, a new
  layout parent, an inherited value of the parent, a property
  registration, a transition sample, `dir` and `lang`, a `style` attribute
  and a presentational hint, a new viewport under `vw`, and `attr()`.
  `viper-style`'s `shadow_has`
  `moved_slot::a_moved_slots_boxes_follow_the_new_writing_mode` has a moved
  element between the parent and the layout parent.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `text-decoration-inset-longhand`

- **Problem.** CSS Text Decoration 4 section 2.6 defines
  `text-decoration-inset`, `<length-percentage>{1,2} | auto` (initial `0`,
  not inherited), which moves the start and end of the decoration lines
  an element draws. Upstream builds the longhand in servo builds but
  behind its `layout.unimplemented` preference, which servo builds never
  set, so a servo build's parser dropped every declaration of it and every
  element computed `0px`; percentages sat behind a second preference, off
  in servo builds. Its `auto`, which a painter resolves to keep two
  identical decorations side by side apart, animated in servo builds as
  the font size over 12.5 (at least 1px).
- **Change.** The `servo_pref` line of `text-decoration-inset` goes, and
  `layout.css.text-decoration-inset-percentage.enabled` is on, so the
  property parses, computes and serializes as upstream's code does in its
  other build (two equal values serialize as one, `0 0` as `0px`). An
  `auto` that animates against a length or percentage resolves to half
  the decoration's thickness, clamped to 1px to 2px: `auto` thickness a
  tenth of the font size, a length or percentage of it rounded, and
  `from-font` a tenth of the font size too (the font's own underline
  thickness is not known to the style system).
- **Spots.** `style/properties/longhands.toml` (the entry, with the reason
  in full), `stylo_static_prefs/preferences.toml` (the percentage
  preference), `style/values/computed/text.rs` (the animated `auto`) and
  `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `text_decoration_inset_parses_its_grammar` (the values it
  parses, case-insensitively, refuses and serializes, and its initial
  value) and `text_decoration_inset_stays_out_of_the_shorthand`
  (`text-decoration` takes no inset).
- **Viper proof.** `text_decoration_inset::text_decoration_inset_computes_and_animates`:
  the computed values in a document (font-relative lengths made absolute,
  percentages kept, not inherited), and a transition from `auto` to a
  length sampled halfway.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `has-ancestor-earlier-sibling`

- **Problem.** For `div:has(~ section .c)`, a `.c` inserted (or given its
  class) inside the `section`'s subtree reaches the anchor through
  `invalidate_upwards`'s `AncestorEarlierSibling`: the climb goes up the
  ancestors on the descendant search path, and at each one scans its
  earlier siblings, which lie on the sibling search path up to the anchor.
  The scan returned from the whole walk at the first earlier sibling off
  that path. Below the `section`, an ancestor's earlier sibling is off it
  (it was searched as a descendant, not as a later sibling), so the walk
  ended there and never reached the `section` and the anchor before it.
- **Change.** That scan breaks instead, ending the scan of this ancestor's
  siblings only; the climb goes on to the next ancestor. Within one level
  the early stop is sound: an anchor further back would have flagged every
  sibling after it.
- **Spots.** `style/invalidation/element/relative_selector.rs`
  (`invalidate_upwards`, `AncestorEarlierSibling`).
- **Fork tests.** None: the walk needs a DOM and a restyle, which the
  Viper proofs give.
- **Viper proof.** `cascade_properties::an_insertion_deep_in_a_later_sibling_restyles_its_has_anchor`
  (the property test's counterexample: a `div.c` inserted two levels below
  the `section` after the anchor) and
  `a_class_deep_in_a_later_sibling_restyles_its_has_anchor` (the class added
  to an existing element there): each restyle equals a restyle from scratch.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `light-dark-images`

- **Problem.** CSS Color 5 lets `light-dark()` take two images wherever an
  image is expected (`background-image`, `list-style-image`,
  `border-image-source`, `content`, ...), computed to the one the
  element's used color scheme picks, `none` computing to
  `image(transparent)`. Upstream parses and computes that form
  (`specified::Image`'s `light-dark` arm, `computed::Image`'s
  `to_computed_value`) behind `layout.css.light-dark.images.enabled`, off
  in servo builds, so a declaration holding it was dropped as invalid.
- **Change.** The preference is on. The parse, the computed value and the
  rule cache's color-scheme dependency are upstream's, unchanged.
- **Spots.** `stylo_static_prefs/preferences.toml` (the preference) and
  `stylo_static_prefs/src/lib.rs` (its test).
- **Fork tests.** `test_basic_preferences` asserts the preference.
- **Viper proof.**
  `light_dark_images::light_dark_images_compute_by_color_scheme`: the
  computed value of each property under a light, a dark, an inherited and
  a `normal` color scheme, `none` as `image(rgba(0, 0, 0, 0))`, and the
  forms the grammar refuses.
- **Commands.** `cargo test -p stylo_static_prefs`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-pointer-events-svg-values`

- **Problem.** SVG 2 section 15.6 defines `pointer-events` as `auto |
  bounding-box | visiblePainted | visibleFill | visibleStroke | visible |
  painted | fill | stroke | all | none`, which decides the parts of an SVG
  element (its fill, its stroke, its bounding box) that pointer events
  hit, and whether `visibility` and the paints count. Upstream's
  `PointerEvents` built every value but `auto` and `none` in its other
  build only, and has no `bounding-box`, so a servo build dropped such a
  declaration as invalid.
- **Change.** The eight variants of the other build only build in servo
  builds too, and a `BoundingBox` variant builds in servo builds; the
  other build keeps upstream's set. The derived parser takes each keyword
  case-insensitively, and the derived serializer writes it in lowercase
  (`visiblepainted`), the forms WPT's `pointer-events-valid.svg` and
  `pointer-events-computed.svg` expect. The property stays inherited and
  discretely animated; what each value hits is the embedder's.
- **Spots.** `style/values/specified/ui.rs` (`PointerEvents`) and
  `style/properties/declaration_block.rs` (its test).
- **Fork tests.** `servo_pointer_events_svg_values_tests::pointer_events_parses_its_svg_values`:
  every value and two case variants parse and serialize; the forms the
  grammar refuses are dropped; the initial value is `auto`.
- **Viper proof.**
  `pointer_events::pointer_events_svg_values_compute_and_inherit`: each
  value's specified, computed and serialized forms, from a declaration and
  from the presentation attribute, inherited into SVG and HTML children.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Standard, so a candidate; a draft goes to the Viper owner
  first.

## Patch `exact-quarter-turns`

- **Problem.** CSS Transforms 1 section 9 gives each rotation function the
  matrix of its angle's sine and cosine. Upstream built it with euclid's
  `Transform3D::rotation` from the angle in radians, whose `sin` and `cos`
  of a quarter turn are not exact: `rotate(90deg)` held 6.1e-17 where the
  matrix holds 0, and four such rotations composed to
  `[1, -4.44e-16, 4.44e-16, 1, ...]`, not the identity, which script reads
  through `getComputedStyle`, `getScreenCTM` and `DOMMatrix`.
- **Change.** `rotation` builds the matrix with euclid's formula; when the
  angle in degrees is a whole multiple of 90 (`%` is exact, so `0.25turn`,
  `100grad` and `-450deg` qualify, and a radian value never does) it uses
  the exact sine and cosine, 0 and ±1, and every other angle takes
  euclid's path as before, bit for bit. `ToRadians` gains `degrees32`, the
  degrees its `radians64` converts. Arithmetic only.
- **Spots.** `style/values/generics/transform.rs`: `ToRadians`, `rotation`
  and the rotations of `TransformOperation::to_3d_matrix`, and the test
  module.
- **Fork tests.** `exact_quarter_turns_tests`: `rotate()` by 90, 180, 270,
  360, 720, -90 and -450 degrees, `rotateX(90deg)` and `rotateY(-180deg)`
  give exact matrices; `0.25turn`, `100grad` and `90deg` as specified
  angles do too; 45, 89.99, 1.5707963, -30 and 0.001 degrees give euclid's
  matrix unchanged.
- **Viper proof.** `quarter_turns::quarter_turns_give_exact_matrices`: the
  transform lists a `DOMMatrix` parses, quarter turns in each unit exact
  and four of them composing to the identity. WPT's
  `svg/types/scripted/SVGGraphicsElement.getScreenCTM.html` ("friendly
  rotations that add up to 360deg") passes with it.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `overscroll-behavior-ungate`

- **Problem.** CSS Overscroll Behavior 1 section 2 defines
  `overscroll-behavior-x`, `-y`, `-block` and `-inline` (`auto`,
  `contain`, `none`) and their shorthand `overscroll-behavior` for every
  user agent. Upstream builds them in servo builds but behind its
  `layout.unimplemented` preference, which servo builds never set, so a
  servo build's parser dropped every declaration of them: a page's
  `overscroll-behavior: contain` on a modal could not stop a wheel or a
  key from scrolling the page behind it. Setting the preference instead
  would also enable 51 other properties it gates, with nothing behind
  them.
- **Change.** The `servo_pref` line of each of the four longhands and of
  the shorthand goes, and their value type gains the specification's
  `chain` keyword (section 2: it chains the scroll as `auto` does), which
  upstream's `auto | contain | none` lacked. The values parse, compute
  and serialize as upstream's derives make them.
- **Spots.** `style/properties/longhands.toml` and
  `style/properties/shorthands.toml` (the entries, with the reason in
  full), `style/values/specified/box.rs` (the `chain` variant) and
  `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `overscroll_behavior_parses_in_servo_builds`: each
  longhand parses its four keywords, case-insensitively, and refuses
  others; the shorthand takes one or two values and serializes two equal
  ones as one; the initial value is `auto`.
- **Viper proof.** `fork_patches::overscroll_behavior_ungate`: the
  longhands and the shorthand compute, the logical ones map to x and y by
  the writing mode, they are not inherited, `getComputedStyle` lists the
  four longhands, and a sample of the properties the preference still
  gates stays dropped.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `flow-start-end`

- **Problem.** CSS Box Alignment's `flow-start` and `flow-end` (CSSWG
  resolution of 2026-08-05 on w3c/csswg-drafts#14052) are value aliases of
  `flex-start` and `flex-end` that also respond to `grid-auto-flow` and
  grid-lanes reversals, and the canonical values of both: upstream WPT's
  css/css-align/parsing pages assert that they parse in the six alignment
  longhands and the three `place-*` shorthands, that a specified value
  keeps the written keyword, and that a computed `flex-start`/`flex-end`
  serializes as `flow-start`/`flow-end`. Upstream has neither keyword, so
  a declaration using one was dropped, and computed values read back in
  the old spelling.
- **Change.** `AlignFlags` gains `FLOW_START` (18) and `FLOW_END` (19),
  written as `flow-start`/`flow-end`, parsed where `flex-start`/`flex-end`
  are (`<content-position>` and `<self-position>`), listed with them for
  `CSS.supports` and flipped as their aliases. The value types the six
  properties hold, `ContentDistribution`, `SelfAlignment` and
  `ItemPlacement`, take hand-written `ToComputedValue` and
  `ToResolvedValue` (`flow_alias_conversions!`), since the derives of a
  non-generic type clone it without converting its fields: computing maps
  `flow-*` to `flex-*` (`to_flex_alias`), so a computed value holds only
  the `flex-*` form and layout and the other readers of computed values
  see no new value, and resolving maps `flex-*` to `flow-*`
  (`to_flow_alias`), so the computed style serializes in the canonical
  form, and a declaration made back from a resolved value (a computed
  shorthand's longhands) keeps it; the `safe`/`unsafe`/`legacy` bits are
  kept. `justify-items`'
  computed value, which copies its specified value, takes the same map,
  and `ComputedJustifyItems` a hand-written `ToResolvedValue`.
  Grid-lanes and `grid-auto-flow` reversals don't exist in servo builds,
  so the aliases are exact.
- **Spots.** `style/values/specified/align.rs` (the values, their names,
  the parsers and keyword lists, `flip_position`, the two conversions),
  `style/values/computed/align.rs` (`justify-items`' computed value) and
  `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `flow_start_end_parse_and_keep_their_spelling` (the six
  longhands' values with and without `safe`/`unsafe`, case-insensitively,
  the refused forms, the three shorthands), `flow_start_end_compute_as_flex_and_resolve_as_flow`
  (the two maps with each flag bit, the other values unchanged, the
  context-free halves of the value types' conversions) and
  `flow_start_end_flip_as_their_aliases`.
- **Viper proof.** `flow_start_end::flow_start_end_compute_in_their_canonical_form`
  (each longhand's computed value of every alias spelling), with
  `flow_start_end_compute_through_the_shorthands_and_inheritance` and
  `flow_start_end_are_supported_and_their_misspellings_refused` beside it,
  and viper-layout's `flow_start_and_flow_end_lay_out_as_their_flex_aliases`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `infinite-literal-calc`

- **Problem.** A dimension literal past `f32`'s range (`margin: 1e88px`,
  `width: 3100108000000000000000000000614891469099px`) parses to an
  infinite value, and upstream's `serialize_specified_dimension` wrote it
  as `infinity * 1px`: the inside of a `calc()` without the `calc()`
  (CSS Values 4's degenerate numeric constants: an infinite length is
  `calc(infinity * 1px)`). That text does not parse, so a second parse
  dropped the declaration. Viper's fuzz target `css_sheet` found it nine
  times in an hour.
- **Change.** `serialize_specified_dimension` wraps a value that is not
  finite in `calc()` as if it were one; a finite value takes upstream's
  path unchanged. A calculation's leaves called the same function, so
  `Leaf` gets a hand-written `ToCss` that writes each leaf's dimension
  bare through `serialize_calc_leaf_dimension` (upstream's body), as the
  derive did, and a calculation serializes exactly as before.
  `NoCalcResolution` gains `unitless_value` and `unit`, which the other
  leaves have.
- **Spots.** `style/values/mod.rs`, `style/values/specified/calc.rs`
  (`Leaf`'s `ToCss`), `style/values/specified/resolution.rs` and
  `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `a_literal_past_f32s_range_serializes_inside_calc`
  (lengths, a percentage, an angle, a time and a number past the range,
  positive and negative, each parsing again to itself) and
  `calculations_and_finite_values_serialize_as_before`.
- **Viper proof.** `serialize_round_trips::a_length_past_f32s_range_serializes_inside_calc`:
  the fuzz inputs' properties through a constructed sheet's rules.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `invalid-selector-nul`

- **Problem.** A forgiving selector list (`:is()`, `:where()`) keeps an
  invalid selector as its source text, which serializes as written.
  CSS Syntax 3's preprocessing replaces U+0000 with U+FFFD before
  tokenizing; cssparser's tokenizer does that inside each token, but the
  kept text was the raw slice. So `:is(\x0b\0)` (a vertical tab, which is
  not CSS whitespace, then a NUL) serialized with the NUL, and its second
  parse read a U+FFFD type selector: another selector.
- **Change.** `Selector::new_invalid` keeps the text with each NUL as
  U+FFFD. It is the one place where the fork keeps a selector's raw input.
- **Spots.** `selectors/parser.rs`: `new_invalid` and the test module.
- **Fork tests.** `an_invalid_selector_keeps_the_preprocessed_text`.
- **Viper proof.** `serialize_round_trips::an_invalid_selector_keeps_a_nul_as_u_fffd`.
- **Commands.** `cargo test -p selectors --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `general-enclosed-closed`

- **Problem.** A `<general-enclosed>` in a media or container query, and
  `@supports`' unknown syntax, declarations and `selector()`, keep their
  source text and serialize it as written. CSS Syntax 3 closes a block,
  function, string, comment or URL that the input ends inside, so a
  query can parse from text that lacks closers, and the kept text lacked
  them too: the media text `((` serialized as `(()`, then as `(())`, so
  it settled only on the second round. Viper's fuzz target `css_values`
  found it 6,197 times in an hour.
- **Change.** `parser::closed_source_text` takes the kept text and
  appends what closes it, innermost first, by the rules of a custom
  property's value (`parse_declaration_value_block`): `)`, `]` and `}` for
  blocks and functions, the opening quote for a string, `*/` (or `/`) for
  a comment, `)` for a URL and U+FFFD for an escape of the end. An escaped
  quote, URL parenthesis or backslash does not count as a closer, and a
  backslash that escapes a string's end is dropped. The five sites use it.
- **Spots.** `style/parser.rs` (the helper and the test module),
  `style/queries/condition.rs` (both `GeneralEnclosed` forms) and
  `style/stylesheets/supports_rule.rs` (`FutureSyntax`, `Declaration` and
  `selector()`).
- **Fork tests.** `source_text_closes_what_the_input_left_open` (each
  closer, the escaped forms, and closed text left as it is),
  `a_media_list_left_open_settles_in_one_round` and
  `a_supports_condition_left_open_settles_in_one_round`.
- **Viper proof.** `serialize_round_trips::a_media_query_list_left_open_settles_in_one_round`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `cross-fade`

- **Problem.** CSS Images 4's `cross-fade()` (section 2.6) mixes images
  and colours by their percentages wherever an image is expected.
  Upstream parses and computes it (`specified::Image`'s `cross-fade` arm,
  `CrossFade::parse_args`, the derived computed value) behind
  `layout.css.cross-fade.enabled`, off in servo builds, so a declaration
  holding it was dropped as invalid.
- **Change.** The preference is on. The parse and the computed value are
  upstream's, unchanged; the serialization is `cross-fade-serialize`'s.
- **Spots.** `stylo_static_prefs/preferences.toml` (the preference) and
  `stylo_static_prefs/src/lib.rs` (its test).
- **Fork tests.** `test_basic_preferences` asserts the preference.
- **Viper proof.** `cross_fade::cross_fade_parses_and_computes`: the
  specified and computed values of `background-image` with colours,
  images, nested `cross-fade()`s and clamped percentages, `CSS.supports`,
  and the forms the grammar refuses.
- **Commands.** `cargo test -p stylo_static_prefs`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `cross-fade-serialize`

- **Problem.** CSS Images 4 writes `<cf-image> = [ <image> | <color> ] &&
  <percentage [0,100]>?`, so the canonical order is the image, then its
  percentage, and upstream WPT's
  `css/css-images/cross-fade-computed-value.html` asserts
  `cross-fade(rgb(255, 0, 0) 50%, rgb(0, 128, 0) 50%)`. Upstream derived
  `GenericCrossFadeElement`'s `ToCss` from its fields, the percentage
  first, so `cross-fade(red 30%, white)` serialized as
  `cross-fade(30% red, white)` in the specified and the computed value.
- **Change.** `ToCss` leaves the derive and is written by hand: the image,
  then a space and the percentage when one was given. The parse, which
  takes the percentage before or after the image, is unchanged, so every
  serialization parses back to the same value.
- **Spots.** `style/values/generics/image.rs` (the derive and the
  implementation) and `style/properties/declaration_block.rs` (its test).
- **Fork tests.** `cross_fade_writes_each_image_before_its_percentage`:
  four values written in both orders, nested, with a `url()` and a
  gradient, each serialized image first and parsed back to the same
  value, and five forms the grammar refuses.
- **Viper proof.**
  `cross_fade::cross_fade_serializes_each_image_before_its_percentage`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `font-family-css-wide`

- **Problem.** CSS Fonts 4 section 2.1 says an unquoted family name must
  not be a CSS-wide keyword or `default`. Upstream's `SingleFontFamily`
  parser reserves `inherit`, `initial`, `unset`, `revert` and `default`
  but not `revert-layer`, which CSS Cascade 5 added later. So
  `font-family: a, revert-layer` parsed, and so did the `font` value
  `medium revert-layer` that `FontFaceSet.load()` reads, which WPT's
  `css/css-font-loading/fontfaceset-load-css-wide-keywords.html` expects
  to throw a `SyntaxError`.
- **Change.** `revert-layer` joins the reserved words. As for the
  others, a lone reserved word is no family name; quoted, or followed by
  more words (`revert-layer b`), it still names one.
- **Spots.** `style/values/computed/font.rs` (`SingleFontFamily::parse`)
  and `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `css_wide_keywords_and_default_are_no_unquoted_family_name`
  (each reserved word in `font-family`, first and last, in `font`, and in
  capitals) and
  `css_wide_keywords_still_name_families_quoted_or_with_more_words`.
- **Viper proof.**
  `font_family_css_wide::css_wide_keywords_and_default_are_no_unquoted_family_name`
  in `viper-style`, and the WPT test above in a document and a worker.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `cross-fade-percent-range`

- **Problem.** CSS Images 4 writes `<cf-image> = <percentage [0,100]>? &&
  [ <image> | <color> ]`, so `cross-fade(101% red, green)` is invalid, as
  WPT's `css/css-backgrounds/parsing/background-image-invalid.html`
  expects. Upstream's `CrossFadeElement::parse_percentage` clamped a
  literal over 100% to 100%, citing csswg-drafts#5333 (still open).
- **Change.** A literal percentage over 100% fails to parse as the
  image's percentage, so the `cross-fade()` fails. A `calc()` percentage
  is not refused and still clamps (`clamp_to_hundred` sets its clamping
  mode), at computed value, as WPT's `cross-fade-computed-value.html`
  asserts.
- **Spots.** `style/values/specified/image.rs`
  (`CrossFadeElement::parse_percentage`) and
  `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `cross_fade_refuses_a_literal_percentage_over_100`
  (leading and trailing percentages over 100% refused, 0% and 100% kept,
  a `calc()` over 100% still parsed).
- **Viper proof.**
  `cross_fade::cross_fade_refuses_a_literal_percentage_over_100` in
  `viper-style`, and the WPT test above.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-media-pseudos`

- **Problem.** Selectors 4 section 10 defines the media state
  pseudo-classes `:playing`, `:paused`, `:seeking`, `:buffering`,
  `:stalled`, `:muted` and `:volume-locked`, and HTML says which media
  elements each matches. Upstream lists them in Gecko's pseudo-class table
  only, with the element state bits `stylo_dom` already has for them, so
  servo's parser refused every selector holding one (upstream WPT's
  `css/selectors/media/` pages stop at `CSS.supports("selector(:playing)")`).
- **Change.** Seven `NonTSPseudoClass` variants, named as Gecko's
  (`Buffering`, `Muted`, `Paused`, `Playing`, `Seeking`, `Stalled`,
  `VolumeLocked`): servo's parser takes their names (ASCII
  case-insensitively), they serialize in lower case, and `state_flag`
  gives Gecko's bits: `PAUSED` for `:playing` and `:paused`, `SEEKING`,
  `BUFFERING`, `STALLED` and `MUTED`, and none for `:volume-locked`. The
  invalidation's `ElementWrapper` already matched `:playing` and
  `:paused` against a snapshot's `PAUSED` bit for an HTML media element
  (`TElement::is_html_media_element`), since `:playing` is the bit's
  absence, which the generic `intersects(flag)` path cannot say; that arm
  is no longer Gecko-only. Which elements match the live state stays the
  embedder's `match_non_ts_pseudo_class`, and the bits its `state`.
- **Spots.** `style/servo/selector_parser.rs` (the enum, `ToCss`,
  `state_flag`, `parse_non_ts_pseudo_class` and the test module) and
  `style/invalidation/element/element_wrapper.rs` (the `cfg`).
- **Fork tests.** `servo_media_pseudos_parse_serialize_and_flag` (the
  seven names parsed in mixed case and serialized, each one's bit, and the
  style-sharing revalidation of `:volume-locked` alone).
- **Viper proof.** `fork_patches::servo_media_pseudos_parse_in_servo_names`
  in `viper-style`'s `api` tests (the names in a sheet and a DOM query of a
  dialect that leaves names to the style engine); once Viper matches them
  (CSS-MEDIA-PSEUDOS-1), also `media_pseudos::media_pseudos_parse_match_and_invalidate`
  in its `cascade` tests: matching from viper-dom's media flags, and the
  restyle after a change, `:has()` included.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `font-src-supported`

- **Problem.** CSS Fonts 4 section 4.3 parses each `src` component and
  leaves out one that fails or whose format or technology the user agent
  does not support; a list with none left is invalid. Upstream's servo
  build compiles `layout.css.font-tech.enabled` off, so `tech()` never
  parsed and every component carrying one was dropped (upstream WPT's
  `css/css-fonts/parsing/font-face-src-tech.html`), and it kept every
  `format()`, so `format(svg)` or an unknown string stayed in the parsed
  list and in the serialized `src`, and a `src` of nothing else was valid.
- **Change.** The preference is on, which also lets `@supports` parse
  `font-format()` and `font-tech()`. In servo builds,
  `FontFaceSourceFormat::is_supported` keeps the keywords `collection`,
  `opentype`, `truetype`, `woff` and `woff2`, the same names as strings,
  and the legacy strings `opentype-variations`, `truetype-variations`,
  `woff-variations` and `woff2-variations`, in any ASCII case;
  `FontFaceSourceTechFlags::SUPPORTED` holds every technology but
  `features-graphite`, `color-svg`, `palettes` and `incremental`.
  `Source::parse` fails a `url()` component outside either set, so
  `SourceList::parse` leaves it out as it leaves out a parse error, and
  the servo `eval_font_format` and `eval_font_tech` answer from the same
  sets instead of false. The sets are what Viper's font stack loads and
  applies; Viper's tests hold them to its own.
- **Spots.** `style/font_face.rs` (the two sets, `Source::parse` and the
  test module), `style/stylesheets/supports_rule.rs` (the servo
  evaluators), `stylo_static_prefs/preferences.toml` and
  `stylo_static_prefs/src/lib.rs` (its test).
- **Fork tests.** `font_src_supported_keeps_supported_technologies`,
  `font_src_supported_drops_unsupported_components`,
  `font_src_supported_formats` and
  `font_src_supported_supports_conditions` in `style/font_face.rs`, and
  `test_basic_preferences` in `stylo_static_prefs`.
- **Viper proof.** `font_face_src` in `viper-style` (the serialized `src`
  of each technology and format, a list with an unsupported component,
  one with none left, and `@supports`); `aat_kerning` in `viper-text`
  (the shaper applies a `kerx` pair); and `fonts::tests::src_tech` in
  `viper-exec`, where a face per kept technology, served a font carrying
  it, loads.
- **Commands.** `cargo test -p stylo --features servo --lib font_src_supported`
  and `cargo test -p stylo_static_prefs`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-zoom-property`

- **Problem.** CSS Viewport 1 section 3 defines `zoom` (a number or a
  percentage, not inherited, its effective zoom the product of the flat
  tree ancestors' values) for every user agent. Upstream's servo build
  compiles the whole model: the effective zoom on each style, absolute
  lengths multiplied by it at computed-value time, `font-size` and the
  zoom-dependent inherited lengths recomputed, and resolved values divided
  by it. But the property sat behind `layout.unimplemented`, which servo
  builds never set, so every `zoom` declaration was dropped. Setting that
  preference instead would also enable about fifty properties it gates,
  with nothing behind them. Its `enabled_in = "chrome"` means that
  removing the gate alone would leave it parsing in user agent sheets
  only.
- **Change.** `zoom`'s `servo_pref` is `layout.css.zoom.enabled`, the
  preference its other build already uses, and the servo build compiles it
  on. A property whose preference passes is enabled in every origin, so
  author sheets and `style` attributes parse it; `document` stays a user
  agent sheet's value, and negative values stay invalid.
- **Spots.** `style/properties/longhands.toml` (the entry, with the
  reason), `stylo_static_prefs/preferences.toml`,
  `stylo_static_prefs/src/lib.rs` (its test) and
  `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `zoom_parses_in_servo_builds` (numbers, percentages,
  `normal` in any case and `calc()` parse; negatives, `reset`, `document`,
  lengths and `auto` do not; the initial value is `1`;
  `animation-timeline` is still gated) and `test_basic_preferences`.
- **Viper proof.** `fork_patches::servo_zoom_property_computes` in
  `viper-style`: the computed `zoom`, the effective zoom of nested
  elements, a zoomed element's computed absolute length and font size,
  and its resolved values unzoomed.
- **Commands.** `cargo test -p stylo --features servo --lib zoom_parses`
  and `cargo test -p stylo_static_prefs`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-css-masking`

- **Problem.** CSS Masking 1 defines `mask-image`, `mask-mode`,
  `mask-repeat`, `mask-position`, `mask-clip`, `mask-origin`,
  `mask-size`, `mask-composite`, `mask-type` and the `mask` shorthand for
  every user agent, and the Compatibility Standard (section 3.4.1) their
  `-webkit-` names as legacy name aliases. Upstream builds them in servo
  builds behind its `layout.unimplemented` preference, which servo builds
  never set, so a servo build dropped every declaration of them: a page's
  icons drawn as `mask-image` over a background colour had no image to
  fetch, and an embedder could neither load nor paint a mask. Setting the
  preference instead would enable 34 other entries it gates.
- **Change.** The `servo_pref` line of the ten longhands and of the
  `mask` and `mask-position` shorthands goes; nothing else changes. The
  values parse and compute as upstream's (`mask-image` keeps its
  anonymous-CORS URL parse), and the `-webkit-` aliases are upstream's
  (`mask-mode` and `mask-type` have none).
- **Spots.** `style/properties/longhands.toml` and
  `style/properties/shorthands.toml` (the entries, with the reason) and
  `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `css_masking_parses_in_servo_builds`: each longhand
  parses and serializes a value of its own, the `-webkit-` aliases parse
  theirs, both shorthands parse, `mask-composite` refuses WebKit's
  `source-over`, and `-webkit-mask-mode` and `-webkit-mask-type` are no
  names.
- **Viper proof.** `fork_patches::servo_css_masking`: the longhands and
  the shorthand compute, are not inherited, and `getComputedStyle` lists
  them; Basic's unknown names (the unprefixed `mask-position-x` and `-y`)
  stay dropped.
- **Commands.** `cargo test -p stylo --features servo --lib servo_css_masking`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `unresolved-url-equality`

- **Problem.** In servo builds `CssUrl`'s `PartialEq` compares only the
  resolved URL (upstream's "maybe we care about equality of the specified
  values if present? Seems not"). A relative `url()` parsed against a base
  it cannot join stays unresolved, and an embedder may resolve it later, as
  Viper does for a `style` attribute's. Every two such URLs were equal.
  Style sharing (`sharing/checks.rs`, `have_same_style_attribute`) compares
  `style` attribute blocks by value, so siblings and cousins whose
  attributes differed only in such a URL shared one style: the second
  element computed the first one's image, which it then fetched and
  painted instead of its own.
- **Change.** Two unresolved URLs are equal when their original texts are;
  a resolved URL compares by its resolved value, as upstream's.
- **Residual.** Equal unresolved text compares equal even if the two bases
  differ; before, every unresolved pair did.
- **Spots.** `style/url/servo.rs` (`impl PartialEq for CssUrl`) and
  `style/properties/declaration_block.rs` (the test module).
- **Fork tests.** `unresolved_urls_are_equal_only_when_written_alike`:
  `style` attribute blocks parsed against `about:blank` with `url(a.png)`
  and `url(b.png)` differ, with the same text they are equal, and so for
  `mask-image`; against an `https:` base the resolved URLs compare as
  before.
- **Viper proof.** `fork_patches::unresolved_urls_keep_their_own_text`:
  sibling elements whose `style` attributes differ only in a relative
  `url()` compute their own images.
- **Commands.** `cargo test -p stylo --features servo --lib unresolved_url_equality`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `sheet-ancestor-subject`

- **Problem.** `StylesheetInvalidationSet::collect_invalidations` keys a
  selector with an ancestor combinator on the outermost compound to the left
  of one (an id before a class before a tag), as a subtree invalidation: each
  element carrying that key restyles with its whole subtree. A sheet that
  arrives late with `.news .title` therefore restyles every element below
  `.news`, though only the `.title` elements there can match. On npr.org one
  such sheet restyled all of `body` after `load` (about 5,000 elements, 134
  to 158 ms per run, none of whose values changed); on Wikipedia's article
  page about 5,600 elements before `load` (Viper STYLE-INVALIDATION-SCOPE-1,
  #5285, measure 7484817035).
- **Change.** When the subject compound has a key too (Stylo's order: id,
  class, tag) and only descendant, child and sibling combinators lie between
  the subject and the ancestor key's compound, the selector files the pair
  (`pairs`, by the ancestor key) instead of the subtree invalidation. The
  walk keeps a count of the subject keys active above the element: an
  element carrying an active subject key restyles itself; an element
  carrying an ancestor key, now or in its snapshot, makes its subject keys
  active for its descendants and inactive again after them. A key that
  cannot be counted in (out of memory) restyles that element's subtree, as
  upstream did.
- **Why it is exact.** Every element the selector matches carries the
  subject key, and the compound left of an ancestor combinator matches one
  of its ancestors (sibling combinators after it stay among that
  ancestor's descendants); the walk follows the flat tree, whose ancestors
  include the tree's own. The snapshot covers keys removed in the same
  batch, as upstream's buckets do. A restyled element's inherited changes
  reach its descendants through the cascade, as any restyle's do.
- **Unchanged.** A subject of no key (`.a *`), a pseudo-element,
  `::slotted()` or `::part()` combinator anywhere in the selector, selectors
  with no ancestor key, and full invalidations.
- **Spots.** `style/invalidation/stylesheets.rs` (`Invalidation` derives
  `Clone`; the `pairs` field, `invalidate_fully`, `is_empty`,
  `process_style`, `subjects_below`, `carries_active`, `count`,
  `process_invalidations_in_subtree`, `collect_invalidations`,
  `insert_pair`).
- **Fork tests.** None: the walk needs a DOM and a restyle, which the Viper
  proofs give.
- **Viper proof.** `cascade fork_patches::sheet_pairs`: a subject below its
  ancestor key restyles alone; an absent ancestor key restyles nothing; a
  widget-scoped id restyles that widget's subjects; a tag subject; a subject
  of no key keeps the subtree; child and sibling combinators; the ancestor
  key and the subject key removed in the same batch as the rule; insert,
  delete, a selector change and a disabled sheet; a new query container, a
  shown box, `::before`, an inherited custom property, nesting and `@scope`;
  a shadow root's sheet. Each restyle equals a restyle from scratch.
  `cascade_properties` adds ancestor-key selectors to its grammar.
- **Commands.** `cargo test -p viper-style` in Viper with the pin.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `registered-custom-transitions`

- **Problem.** `ElementAnimationSet::start_transition_if_applicable` starts a
  transition only when `allow_discrete` or the property is not discretely
  animated, and `PropertyDeclarationId::is_discrete_animatable` answers true
  for every custom property (upstream's TODO, bug 1885995). So a registered
  custom property never transitioned without `transition-behavior:
  allow-discrete`: `transition: --x 1s` on a registered `<length>` jumped to
  the new value, where Chrome 158 interpolates it (Viper
  CSS-REGISTER-PROPERTY-1, #5537: 19 of WPT's
  `css/css-properties-values-api/animation/custom-property-transition-*`
  files).
- **Change.** For a custom property the discreteness check is left to the
  one that follows it, `from.interpolable_with(&to)`: a registered typed
  value (`<length>`, `<color>`, `<number>`, their lists, transforms)
  interpolates and transitions; an unregistered or `*` value, or two values
  of different types of one syntax, does not, and stays discrete (it
  transitions with `allow-discrete` alone, as before). Longhands are
  unchanged.
- **Chrome 158.** Measured on #5537: a registered `--x` from `20px` to
  `120px` is `70px` at 500 ms of a 1 s linear transition; transitions start
  from a registered initial value, inherited and not; `transition-property:
  all` transitions no custom property, registered or not, with or without
  `allow-discrete`, which the fork's `all` expansion (longhands only)
  already gives.
- **Left.** A registered `<transform-function>` is parsed as a whole
  transform list, `none` and several functions included (upstream's TODO
  for bug 1884606), so with `<transform-function> | none` or
  `<transform-function> | <transform-list>` such a pair interpolates where
  it should change discretely. That is a parse fix, left to Viper's
  CSS-REGISTER-PROPERTY-2.
- **Spots.** `style/servo/animation.rs`
  (`ElementAnimationSet::start_transition_if_applicable`).
- **Fork tests.** None: a transition needs a cascade and a restyle, which
  the Viper proofs give.
- **Viper proof.** `cascade fork_patches::registered_transitions`: a
  registered `<length>`, `<color>` and `<number>` at mid-time; from a
  registered initial value, inherited and not; an unregistered value and a
  mixed-type pair stay discrete; `all` covers no custom property. They fail
  at the pin before this patch (two of four) and pass with it.
- **Commands.** `cargo test -p viper-style` in Viper with the pin.
- **Upstream.** Generic (bug 1885995), so a candidate; a draft goes to the
  Viper owner first.

## Patch `invalid-selector-css-trim`

- **Problem.** A forgiving selector list (`:is()`, `:where()`) keeps an
  invalid selector as its source text, trimmed, and serializes it as
  written. The trim was Rust's `str::trim`, which drops every Unicode
  `White_Space` character: U+000B, U+0085, U+00A0, U+2000 to U+200A and
  others. CSS Syntax 3 section 4.2's whitespace is only space, tab and the
  newlines (LF, CR, FF before preprocessing); the others are a delimiter
  (U+000B) or name characters. So Viper's fuzz target `css_sheet` found
  `:is(\x0b\u{FFFD}\nh)`, invalid for its vertical tab, kept as
  `\u{FFFD}\nh`: its second parse read the valid selector `\u{FFFD} h`
  and serialized as `:is(\u{FFFD} h)`, another selector.
- **Change.** `Selector::new_invalid` trims `attr::SELECTOR_WHITESPACE`
  (space, tab, LF, CR, FF) only. `invalid-selector-nul`'s fork test now
  expects the vertical tab kept (`:is(\x0b\u{FFFD})`).
- **Spots.** `selectors/parser.rs`: its imports, `new_invalid` and the test
  module.
- **Other trims.** The fork's other `trim`, `trim_start` and `trim_end`
  calls on text do not keep CSS source for serialization: a font tag's
  ASCII padding (`values/computed/font.rs`), an unknown property's name in
  an error report (`properties/declaration_block.rs`) and a percentage
  token's own text (`values/specified/percentage.rs`, whose token holds no
  whitespace). `custom_properties.rs` trims ASCII whitespace, which is
  CSS whitespace.
- **Fork tests.** `an_invalid_selector_trims_only_css_whitespace`, and
  `an_invalid_selector_keeps_the_preprocessed_text`'s new expectations.
- **Viper proof.** `serialize_round_trips::an_invalid_selector_keeps_non_css_whitespace`,
  and the regression
  `fuzz/regressions/css_sheet/crash-8c2429e73500000340bdea14871faddca06807f6`.
- **Commands.** `cargo test -p selectors --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `animation-sample-values`

- **Problem.** A servo build samples animations in its normal traversal
  (`animation-sample-replacements`): the animation replacement hints swap the
  element's transitions and animations levels for the set's values at the
  context's time, then the element cascades again in full. When only the
  time moved, that cascade recomputes every longhand from the same rules
  and the same parent, `var()` substitution and the parse of the
  substituted values included, to change the few animated ones. On a
  measured page (Viper #5810, Tailwind `animate-pulse` placeholders) each
  sample restyled about 53 elements at about 35 µs each, 46% of the page's
  style traversal before `load`; 41% of that was `var()` substitution and
  parsing.
- **Change.** `compute_style`'s `CascadeWithReplacements` asks
  `sample_values::without_cascade` first. It builds the new style from the
  last one (`StyleBuilder::for_derived_style`, with the new rule node and the
  last style's `attr()` references) and applies each declaration of the new
  animations level with its longhand's cascade function
  (`CASCADE_PROPERTY`), in a context that computes as the cascade does
  (`for_animation` off, so `opacity` clamps). It does so only when:
  - the hint holds the animation replacements and nothing else, as
    `finish_restyle`'s `levels_replaced` reads it;
  - the element has a last primary style with a rule node, and no eager
    pseudo-element or visited style;
  - the last style read no font metrics, container size, tree-counting
    function or `attr()`, the inputs `keep_old_style` refuses too;
  - neither rule node holds a transitions level, and both animations levels
    declare the same longhands, all among `opacity`, `transform`,
    `translate`, `rotate` and `scale`. No other longhand's computed value
    reads them; `font-size`, `color`, `line-height`, `writing-mode`,
    `direction`, `zoom`, the `font-*` longhands and custom properties are
    never in the set;
  - no important declaration of the rule node declares one of them;
  - `opacity` is not zero before or after: the style adjuster marks a
    zero-opacity subtree in flags the children inherit.

  Every other element cascades as before, and `process_animations` runs
  unchanged on the result. `take_sampled` counts the styles built so, per
  thread.
- **Checked mode.** In builds with debug assertions, and with the feature
  `keep-old-style-checked` in any build, each such style is cascaded anyway
  and must have the cascade's rule node, no eager pseudo-element style, and
  its values (`keep_old_style::checked::compare_values`, now shared).
- **Spots.** `style/sample_values.rs` (new), `style/traversal.rs` (the
  call and the checked comparison), `style/keep_old_style.rs`
  (`compare_values` and `mismatch` shared), `style/lib.rs`.
- **Fork tests.** None: a restyle needs a `TElement` and a document, which
  the Viper proofs give.
- **Viper proof.**
  `sample_tests::a_time_only_sample_sets_the_values_without_a_cascade` and
  the cases beside it (an `!important` declaration over the animation, a
  transition and an animation on one property, animated `font-size` and
  `color` with `em` and `currentcolor` dependents, an inherited animated
  property, a pseudo-element, iterations, the end and `fill-mode`,
  `animation-composition: add` and `accumulate`, a custom-property
  animation), each equal to a restyle from scratch, with every sample test
  running the checked mode.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `precomputed-hash-mix`

- **Problem.** `PrecomputedHasher`, the hasher of every
  `PrecomputedHashMap`, `PrecomputedHashSet` and the custom-property maps,
  passes the key's precomputed hash through unchanged. string_cache stores
  an atom of seven bytes or less inline (static-set names too, as its
  code generator packs them), and such an atom's `get_hash` is the packed
  data itself: the tag and length in the low byte, then the characters.
  hashbrown takes the bucket from the low bits and the 7-bit tag from the
  top seven, which are zero for names under seven bytes. So short names of
  one length and first character share one probe chain and one tag. On
  Viper #5977's fixture (a sheet of `.c<i % 50> .k<i>` rules) the selector
  map's class bucket and the invalidation class map probed 461 and 250
  groups per operation at 24,000 rules, and the stylesheet invalidation
  set's `active` counts 429: 931 of 1,026 ms of a forced pass and 5,197 of
  5,351 ms of the first restyle after the sheet's switch, growing about
  4.7x when the rules doubled. On the recorded pages the chains stayed
  short (1.0 to 1.6 groups per operation, at most 18), but every tag-name
  lookup compared 3 to 13 keys where one would do.
- **Change.** `selectors::bloom::mix_hash`, MurmurHash3's 64-bit finalizer
  (two multiplies, three shift-xors), a bijection, so dynamic and static
  atoms' hashes and Gecko's lose nothing. `PrecomputedHasher::write_u64`
  stores the mixed hash, and `write_u32` the mixed widened one. No code
  computes or compares a precomputed map hash outside the `Hasher` path:
  the fork has no `raw_entry`, `from_hash`, `hash_one` or stored map hash;
  `sharing`'s class-list sort by `get_hash` and `dom_apis`' subtree filter
  key (`hash_for_bloom_filter`, which must match Gecko's C++) read the
  atom's own hash and are no map's.
- **Spots.** `selectors/bloom.rs`, `style/selector_map.rs`.
- **Fork tests.** `selector_map::precomputed_hashes_of_short_names_spread`:
  `k0` to `k23999` and about 3,500 utility-class names over a 32k-bucket
  table, at most 10 and 4 keys in one bucket, every 7-bit tag taken.
- **Viper proof.** `viper-style`'s `cascade`
  `fork_patches::hash_mix::short_names_spread_over_the_precomputed_hash_maps`;
  the print-media sheet fixture at 6k, 12k and 24k rules, before and after,
  and an ignored release test of it.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** servo/stylo's `main` has the same hasher (read only).
  Report pending (owner, own words).

## Patch `bloom-hash-mix`

- **Problem.** The ancestor Bloom filter takes two 12-bit keys from the
  low 24 bits of a name's 32-bit precomputed hash. For a string_cache atom
  of seven bytes or less that hash is the packed bytes' two halves folded
  together, so a name of up to three bytes has its length and the first
  character's low four bits as its first key, and the 24-bit mask drops its
  third character (`abc` and `abd` are one key pair). On Viper #5977's
  recorded pages, selector names on no ancestor were rejected 100% of the
  time when long and 90.2% (corpus-11), 97.3% (corpus-9), 98.1% (weather)
  and 99.3% (corpus-2) when short; a filter fed mixed hashes rejected them
  all, up to 0.65% more checks fast-rejected.
- **Change.** `selectors::bloom::mix_bloom_hash` (the hasher patch's
  `mix_hash`, folded to 32 bits) at both ends: `collect_selector_hashes`
  stores the mixed key of each ancestor name (the rule and revalidation
  selectors' `AncestorHashes`, the scope bounds' and the relative-selector
  filter's fast reject all collect there), and
  `each_relevant_element_hash` mixes each element hash it gives
  (`StyleBloom`'s push and pop, and Gecko's
  `add_element_unique_hashes`). The style-sharing cache and revalidation
  read the same filter with the same `AncestorHashes`. `dom_apis`' subtree
  filter keys (`hash_for_bloom_filter`) are another filter, whose other end
  is Gecko's C++, and stay unmixed.
- **Spots.** `selectors/bloom.rs`, `selectors/parser.rs`, `style/bloom.rs`.
- **Fork tests.** `bloom::bloom_hash_mix_tests`: a parsed selector's
  ancestor keys are the element end's keys of its names; with `k0` to `k29`
  as ancestors, at most 5 of the 970 selectors `.k30 .x` to `.k999 .x`
  pass the filter, as with long names, and the ancestors' own selectors
  all pass.
- **Viper proof.** `viper-style`'s `cascade`
  `fork_patches::hash_mix::short_named_ancestors_reject_absent_names_as_long_ones_do`,
  and a restyle over a sheet of short class, id and tag pairs; the all-rows
  A/B and the fast-reject rates per row, before and after (#5977).
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Report pending (owner, own words).
## Patch `bloom-attr-hashes-last`

- **Problem.** The style bloom filter holds each ancestor's local name,
  namespace, id, classes and every attribute name but `class`, `id` and
  `style` (`bloom::each_relevant_element_hash`). A selector's ancestor
  hashes (`AncestorHashes`, at most four) take an attribute name only when
  `SelectorImpl::should_collect_attr_hash` says so. Its default is `false`,
  and only the other build's impl overrides it, so in a servo build a
  selector such as `table:is([rules=…]) > … > :is(td, th)` never
  fast-rejected on its attribute: Viper #5966 measured about 3,380 checks
  per load on one page rejected 7.6% of the time, against 100% with the
  names collected. The filter's cost of holding the names was paid anyway.
- **Change.** The servo `SelectorImpl` collects every attribute name but
  `class`, `id` and `style`, as the other build's does. So that no selector
  loses a hash it kept, `AncestorHashes::new` collects in two passes
  (`HashPass`): every kind but attribute names, as before, then attribute
  names into the slots left. With one nearest-first pass a nearer attribute
  took the slot of a farther id or class (27 selectors of a measured
  corpus). The relative-selector filter (`fast_reject`) keeps its one pass.
- **Spots.** `selectors/parser.rs` (`HashPass`, `collect_selector_hashes`,
  `collect_ancestor_hashes`, `AncestorHashes::new`, the test impl and its
  test), `selectors/relative_selector/filter.rs`,
  `style/servo/selector_parser.rs`.
- **Fork tests.** `selectors`
  `parser::tests::attribute_hashes_take_only_the_slots_the_other_kinds_leave`:
  a free slot takes the name, a nearer attribute displaces no farther class,
  and every selector's kept hashes are a superset of those without names.
- **Viper proof.** `viper-style`'s `cascade`
  `bloom_attributes::ancestor_attribute_names_fast_reject_after_the_other_kinds`
  (each collected form rejects without its ancestor and passes with it; a
  nearer attribute leaves a farther class its slot), and the
  attribute-in-ancestor matching tests beside it (`[attr]`, `[attr=v]`,
  `[attr=v i]`, namespaced attributes, quirks mode, attribute changes equal
  to a restyle from scratch).
- **Commands.** `cargo test -p selectors --lib`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `lazy-pseudo-rules-pub`

- **Problem.** An embedder that keeps lazy pseudo-element styles and shares
  one between equal siblings can only tell two of them equal by their
  matched rules, and `Stylist::lazy_pseudo_rules`, which matches them, was
  private: the public `lazily_compute_pseudo_element_style` matches and
  cascades in one call. So the comparison could only come after a full
  cascade, whose style was then dropped (Viper #6233: on a page of 2,000
  list items, 1,999 `::marker` cascades were dropped this way, 78% of its
  style CPU).
- **Change.** `lazy_pseudo_rules` is `pub`. Nothing else changes:
  `lazily_compute_pseudo_element_style` is still `lazy_pseudo_rules` then
  the public `compute_pseudo_element_style_with_inputs`, so an embedder
  calling the two halves gets the same style.
- **Spots.** `style/stylist.rs` (`lazy_pseudo_rules`).
- **Fork tests.** None: visibility only, no code path changes.
- **Viper proof.** `viper-style`'s
  `cascade::pseudo::tests::shared_markers::equal_items_share_without_a_cascade`
  (equal list items share one marker style and cascade it once), with the
  marker tests beside it, each against a full cascade.
- **Commands.** `cargo check -p stylo --features servo`.
- **Upstream.** Generic, so a candidate; a draft goes to the Viper owner
  first.

## Patch `servo-contain-intrinsic-size-auto`

- **Problem.** CSSWG issue 8407 resolved (2023-02-22, at computed-value
  time on 2023-07-12) that `content-visibility: auto` forces
  `contain-intrinsic-size` to gain an `auto` value, so a box whose contents
  are skipped off-screen keeps its last remembered size. Upstream's style
  adjuster adds it (`adjust_for_contain_intrinsic_size`) for its other
  build only, so in servo builds the computed value stayed as declared:
  `none` and `10px` where WPT's
  `css/css-sizing/contain-intrinsic-size/auto-013.html` expects
  `auto none` and `auto 10px` (Viper #6254).
- **Change.** The adjustment, and the `ContentVisibility` import it needs,
  run in every build, with the same body: each of `contain-intrinsic-width`
  and `-height` gains `auto` unless it has it. `adjust_for_contain` stays
  in the other build only.
- **Spots.** `style/style_adjuster.rs` (the import, the method, its call in
  `adjust` and the test); `style/servo/media_features.rs` (the test device
  of `device_media_features_tests` made visible to the crate's tests).
- **Fork tests.** `servo_contain_intrinsic_size_auto_tests::content_visibility_auto_adds_auto_to_contain_intrinsic_size`:
  under `auto`, `none` and `10px` gain `auto` and `auto 10px` and
  `auto none` stay; under `visible` and `hidden` nothing changes.
- **Viper proof.** `viper-style`'s
  `cascade` `fork_patches::cv_auto_intrinsic::content_visibility_auto_adds_auto_to_contain_intrinsic_size`
  (the computed longhands and shorthand, an element and a pseudo-element,
  with `visible` and `hidden` unchanged).
- **Commands.** `cargo test -p stylo --features servo --lib servo_contain_intrinsic_size_auto`.
- **Upstream.** Standard, so a candidate; the Servo book's AI usage policy
  forbids AI-written issues, pull requests and comments, so the owner
  reports it in their own words.

## Patch `initial-values-order`

- **Problem.** `Stylist::rebuild_initial_values_for_custom_properties`
  inserted each registered custom property's initial value in the
  iteration order of two precomputed-hash maps: the script registry and
  each origin's `custom_property_registrations`. That order follows the
  names' hashes and each map's insertion history. `CustomPropertiesMap`'s
  equality is ordered, so two rebuilds of the same registrations could give
  maps that hold the same values and still compare unequal, and a restyle
  read every element whose map came from them as changed (`REPAINT`
  damage, a style-query hint for its children). After
  `precomputed-hash-mix` changed the hashes, Viper #6246 counted 9 to 18
  such restyles a load on a page that registers 30 properties, against 0
  before, and Viper's from-scratch check found 739 differences a load with
  every value equal.
- **Change.** Both maps' entries are read sorted by name (`by_name`), script
  registrations first and a name registered in both taken from the script
  registry, as before. The ordered equality stays: equal registrations now
  give maps in one order.
- **Spots.** `style/stylist.rs` (`rebuild_initial_values_for_custom_properties`,
  `by_name`).
- **Fork tests.** `stylist::initial_values_order_is_by_name_whatever_the_hash_state`:
  two maps of the same names built along other histories (another
  insertion order, a grown and emptied table) list them in one order.
- **Viper proof.** `viper-style`'s
  `fork_patches::initial_values_order::registered_initial_values_are_built_by_name`
  (a document's registered properties come out in name order whatever
  order its sheet registers them in), and Viper #6246's heavy-weather count
  (0 order-only restyles).
- **Commands.** `cargo test -p stylo --features servo stylist::initial_values_order`.
- **Upstream.** Not offered: upstream's AI usage policy forbids
  LLM-written code and prose. A report in the owner's own words is pending.

## Patch `reset-struct-share`

- **Problem.** A cascade gives a style its own copy of a reset struct as
  soon as it sets one of the struct's longhands (`StyleStructRef::mutate`
  clones the borrowed struct, whatever the value set). A universal reset
  rule sets position, border, padding and margin longhands on every
  element, so every distinct `ComputedValues` held its own copies of values
  that every element shares. Viper #5940 measured, at `load` + 10 s:
  heavy-weather 1,069 copies of `border` against 20 distinct values, and
  the six structs' copies held 2,061 KiB against 186 KiB by value (heavy-npr
  2,385 against 191). The rule cache can't share them: it is keyed by the
  whole rule node (655 keys on that page), lives for one traversal, and
  refuses every style whose reset property takes `var()` (all of that
  page's).
- **Change.** `ResetStructShare` (`reset_struct_share.rs`), owned by the
  `Stylist` when the embedder turns it on (`set_reset_struct_share`; off by
  default, and then nothing changes). The cascade notes, per shared reset
  struct, the addresses of the declarations that set its longhands
  (`ResetStructKeys`, in the loop that applies them). At its end, after the
  adjuster, the rule cache's `modified_reset` bookkeeping and the flags,
  each shared struct the style owns is swapped for an equal `Arc`, in this
  order: the default style's, the parent's, or one the table holds under
  the struct's key; otherwise the table keeps it. `PartialEq` decides every
  share: a key only finds candidates, at most `CANDIDATES` (4) of them, the
  oldest replaced, so a block changed in place or a freed block's address
  reused may make a key miss or hold an extra value, never share an unequal
  one. The embedder prunes the values only the table holds after each
  traversal (`prune`). The shared structs are listed in `data.py`
  (`SHARED_RESET_STRUCTS`), one generated arm each: the ten whose copies
  held 32 KiB or more beyond their distinct values on a heavy page in
  Viper #5940's census (position, box, border, padding, margin, outline,
  background, svg, text and ui; column, counters, effects, page and table
  held less).
- **Spots.** `style/reset_struct_share.rs`; `style/properties/data.py`
  (`SHARED_RESET_STRUCTS`, `shared_reset_structs`);
  `style/properties/properties.mako.rs` (`SHARED_RESET_STRUCTS`,
  `LonghandId::shared_reset_struct`, `ResetStructTables`,
  `ComputedValuesInner::share_reset_structs`,
  `StyleBuilder::owned_shared_reset_structs`);
  `style/properties/cascade.rs` (`Cascade::reset_struct_keys`, its note in
  `apply_non_prioritary_properties`, the share step at the end of
  `apply_declarations`); `style/stylist.rs` (`reset_struct_share`,
  `set_reset_struct_share`); `style/lib.rs`.
- **Threads.** The table's lock is uncontended when the traversal runs on
  one thread, as Viper's does. A pooled traversal would want each thread's
  own tables, merged after the traversal.
- **Fork tests.** `reset_struct_share::tests`: equal values share and
  unequal ones never do under one key, the default's and the parent's come
  first; a key holds at most the latest four values; a value no style holds
  leaves the table at the prune.
- **Viper proof.** `viper-style`'s `fork_patches::reset_struct_share`:
  three styles of distinct rule nodes share their reset structs; unequal
  values stay apart; a declaration block changed in place through the CSSOM
  gives every element its new value; a value no element uses leaves the
  table after the next restyle. Viper #5940's census before and after.
- **Commands.** `cargo test -p stylo --features servo --lib reset_struct_share`.
- **Upstream.** Not offered: upstream's AI usage policy forbids
  LLM-written code and prose. Viper's own; no upstream report.

## Patch `overflow-clip-margin-negative`

- **Problem.** CSS Overflow 4's `overflow-clip-margin` took
  `<visual-box> || <length [0,∞]>`. The CSSWG resolved on 2025-01-30
  (w3c/csswg-drafts#11355) to "allow negative lengths in
  overflow-clip-margin, with the obvious effect": the clip edge moves
  inside the visual box. WPT's
  `css/css-overflow/parsing/overflow-clip-margin.html` expects `-10px`,
  `content-box -10px` and `calc(100px - 150px)` (as `calc(-50px)`) valid,
  and `overflow-clip-margin-016`/`017` paint the inward edge. Upstream
  parsed a `NonNegativeLength`, so a negative declaration was dropped and
  the cascaded value stayed (Viper #6119: a box given `-10px` after `40px`
  added 120 by 120 to its scroller, where Chrome 158 gives 100 by 100).
- **Change.** The specified and computed offset is a `Length` instead of a
  `NonNegativeLength`; the parse takes a length of either sign. The visual
  box, the serialization (box first, a zero length dropped) and the
  animation (by computed value) are upstream's.
- **Spots.** `style/values/specified/box.rs` (`OverflowClipMargin`, its
  `Parse`); `style/values/computed/box.rs` (`OverflowClipMargin`);
  `style/properties/declaration_block.rs` (the test).
- **Fork tests.** `overflow_clip_margin_negative_tests::overflow_clip_margin_takes_a_length_of_either_sign`:
  WPT's valid cases, negative ones included, serialize as WPT expects, and
  a percentage, a second length or `margin-box` is still refused.
- **Viper proof.** `viper-style`'s `cascade`
  `fork_patches::overflow_clip_margin_negative::a_negative_overflow_clip_margin_computes`
  (the computed value of each visual box with a negative length), the
  vendored parsing WPT, and viper-layout's and viper-raster's clip-margin
  tests against Chrome 158 (Viper #6327).
- **Commands.** `cargo test -p stylo --features servo --lib overflow_clip_margin_negative`.
- **Upstream.** Not offered: upstream's AI usage policy forbids
  LLM-written code and prose. Viper's own; no upstream report.

## Patch `keyframe-extrapolation`

- **Problem.** Web Animations 1 section 5.3.4 samples a keyframe effect at
  its transformed progress (section 4.9), the iteration progress after the
  effect's easing, which an overshooting easing takes outside `[0, 1]`:
  below 0 the first keyframe interval extrapolates and past 1 the last one
  does. Viper applies an effect's easing itself and writes the result as
  the paused progress, and the sampler clamps a progress past 1 to the end
  keyframe and fills (or, without a backwards fill, drops) one below 0. So
  through `Element.animate()` `contain-intrinsic-size` from `20px 40px` to
  `30px 50px` at 1.5 read `30px 50px`, not `35px 55px`, and `zoom` from 1
  to 2 read 2, not 2.5, while CSS Animations, whose easing is a keyframe's
  timing function, extrapolate (WPT
  `css/css-sizing/contain-intrinsic-size/animation/contain-intrinsic-size-interpolation.html`
  and `css/css-viewport/animations/zoom-interpolation.html`; Viper #6347).
- **Change.** `Animation` gains `extrapolated_progress`, the transformed
  progress (a keyframe offset) the embedder gives a paused animation that
  has a value, its fill already decided, when the easing took it outside
  `[0, 1]`; the paused progress keeps the nearer end, so phases, fills and
  ends are unchanged. With it `get_property_declaration_at_time` takes, for
  each animating property, its first interval before 0 or its last past 1
  (the keyframes that declare the property, as the in-range path finds
  them) and interpolates past the interval's end with its start keyframe's
  easing (`PropertyAnimation::calculate_value`), so each type's `Animate`
  decides the value as it does for CSS Animations. `update_from_other`
  keeps it while the animation stays paused.
- **Spots.** `style/servo/animation.rs` (the field, its three
  initializers, `update_from_other`, `get_property_declaration_at_time`,
  `extrapolate`; the test helpers of `underlying_value_tests` visible to
  the new tests).
- **Fork tests.** `keyframe_extrapolation_tests`: the first interval
  extrapolates before 0 and the last past 1; a property not declared in the
  keyframe next to the end extrapolates its own interval; without the field
  the end holds; a change from style keeps it while paused.
- **Viper proof.** `viper-style`'s
  `animation::script::tests::an_overshooting_easing_extrapolates_the_keyframes`
  (`Element.animate()` with an overshooting easing reads the extrapolated
  value), and the WPT subtests above.
- **Commands.** `cargo test -p stylo --features servo --lib keyframe_extrapolation`.
## Patch `thread-cache-release`

- **Problem.** `BLOOM_KEY` (`style/bloom.rs`) and `SHARING_CACHE_KEY`
  (`style/sharing/mod.rs`) were thread-local `&'static` caches made with
  `Box::leak`: one bloom filter (4,104 bytes) and one style-sharing cache
  (30,920 bytes, 8 depths of 32 candidates) per thread that ever styled,
  leaked on purpose because a thread pool's workers may not run
  thread-local destructors. Viper styles on each agent's own thread. At
  `load` + 10 s, 15 to 17 such threads held 513 to 582 KiB on its heavy
  pages; a release gave back 412 to 480 KiB of PSS. On heavy-weather, 17 frame
  threads that retired during the load left 582 KiB leaked for the
  process's life (Viper #6300's step 0, its #5997 heaptrack owner).
- **Change.** `style/thread_cache.rs`: a `Slot<T>` (a mutex around an
  optional boxed cache) per thread and cache, which the thread-local holds
  strongly and a process registry weakly. `Slot::take` moves the cache
  out, making it when the slot is empty, into a `ThreadCache<T>` guard
  that derefs to it and puts it back when dropped; `StyleBloom` and
  `StyleSharingCache` hold that guard instead of an `AtomicRefMut<'static>`
  and empty the cache before it goes back, as before. A thread's exit drops
  its slots and their caches. `release_idle()`, from any thread, frees
  every cache in a slot, so never one a traversal holds, and drops the
  registry entries of exited threads (registration drops them too, so the
  registry holds at most one entry per live thread and cache). Freeing a
  sharing cache on another thread is sound: it is `Send`, and it is empty
  in its slot, so no element handle in it is dereferenced on drop. A
  second take on one thread while one is held makes its own cache (upstream
  panicked); the last one back stays.
- **Spots.** `style/thread_cache.rs` (new, with its tests);
  `style/bloom.rs` (`BLOOM_KEY`, `StyleBloom::filter`, `StyleBloom::new`;
  `leak_thread_cache` is gone); `style/sharing/mod.rs`
  (`SHARING_CACHE_KEY`, `StyleSharingCache::cache_typeless`,
  `StyleSharingCache::new`); `style/lib.rs` (the module).
- **Fork tests.** `thread_cache::tests`: a released cache is made again
  and a held one is kept; a thread's exit frees its slot and the next walk
  drops its registry entry; a second take on one thread makes its own
  cache.
- **Viper proof.** `viper-style`'s `cascade`
  `fork_patches::thread_cache_release` (a restyle after a release gives
  the styles a fresh document gets; a styling thread's exit leaves no
  registry entry), Viper's gate step `miri` with Miri's leak check on and
  no static-root exemption, and Viper #6300's PSS, restyle-cost and
  heaptrack evidence.
- **Commands.** `cargo test -p stylo --features servo --lib thread_cache`.
- **Upstream.** Not offered: upstream's AI usage policy forbids
  LLM-written code and prose. Viper's own; no upstream report.

## Patch `sharing-parent-index`

- **Problem.** The style-sharing cache (`style/sharing/mod.rs`) keeps, per
  DOM depth, the last 32 elements that were matched, in a linked list whose
  nodes hold the candidates. Both lookups test every candidate in turn, and
  the first test, the parents' style identity, fails for most: on a page of
  16,142 elements 126,608 of 156,573 tests in `share_style_if_possible`, and
  51,629 of 75,920 in `lookup_by_rules` (Viper #6784). Each failed test loads
  a candidate from memory. A candidate that passes it costs more: for every
  one, both elements' parents are found in the flat tree and both parents'
  data borrowed, the target's state is computed and its animations looked up
  under a lock again. Together the sharing lookup was 28% of the first style.
- **Change.** `sharing::by_parent::ByParent` replaces the linked list: an
  array of the candidates' parent-style addresses, an array of slots in
  most-recently-used order and the candidates themselves in place. A lookup
  takes the target's parent-style address, walks the two arrays and calls the
  test only for candidates whose parent style is that one. A target reads its
  parent (`Parent`: the element, its style's identity and
  `safe_for_cousin_sharing`), its state and whether it is animated once; a
  candidate keeps its parent, that answer and its state from its own turn as
  a target. All of them hold for the traversal, as a parent's step ends
  before any child's begins. A candidate's animations are still asked each
  time: its own step may start some after its insertion.
- **What does not change.** The tests' order, which hit moves to the front
  and which candidate is evicted, so the same elements share the same styles.
  The candidates stay inside the cache's one allocation, which
  `thread-cache-release` frees.
- **Layout.** `StyleSharingCandidate`, `SharingCacheBase` and `ByParent` are
  `repr(C)`, as upstream casts the cache between a pointer-sized element type
  and `usize`.
- **Spots.** `style/sharing/by_parent.rs` (new, with its tests);
  `style/sharing/mod.rs` (`Parent`, `StyleSharingCandidate`,
  `StyleSharingTarget`, `SharingCacheBase`, `SharingCache::insert`, the two
  lookups, `test_candidate`; `ValidationData::parent_style_identity` is
  gone); `style/sharing/checks.rs` (`parents_allow_sharing`).
- **Fork tests.** `sharing::by_parent::tests`: over 20,000 random inserts,
  lookups and clears it tests the same candidates in the same order, gives
  the same hits and evicts the same ones as `uluru::LRUCache`, which upstream
  uses and this crate now needs for that test alone; a full cache owns no
  other allocation, and a clear drops every candidate.
- **Viper proof.** `viper-style`'s `cascade`
  `fork_patches::sharing_parent_index`: children of more parents than the
  cache holds follow their own parent; cousins under differently classed
  parents of one style do not share; siblings of different state do not
  share, before and after a change. Viper #6784 also compared every computed
  style of three corpus pages with and without the patch.
- **Commands.** `cargo test -p stylo --features servo --lib sharing`.
- **Upstream.** Not offered: upstream's AI usage policy forbids
  LLM-written code and prose. Viper's own; no upstream report.

## Patch `eager-pseudo-skip`

- **Problem.** `StyleResolverForElement::resolve_style` matches each of the
  five eager pseudo-elements (`::after`, `::before`, `::selection`,
  `::first-letter`, `::first-line`) for every element it resolves, and
  cascades each one that has a rule. It then drops a `::before` or
  `::after` that `eager_pseudo_is_definitely_not_generated`: with no
  `content`, or `display: none`. On two measured pages 97 and 98% of the
  matchings found no rule, and on a news front page, whose sheets name
  `::before` and `::after` on nearly every element, 1,554 of 1,608
  pseudo-element cascades were dropped (Viper #6784).
- **Change, the cascade.** `resolve_pseudo_style` asks
  `content_generates_nothing` of the matched rule node: every declaration of
  `content` in the node and its ancestors, so at every origin, importance
  and layer and in the pseudo-element's own animations, is the keyword
  `none` or `normal`, or there is none. Then no cascade order can give it
  content, and the pseudo-element is dropped at once. A value that only the
  cascade can tell (`var()`, `attr()`, `inherit`, `revert` and every other
  CSS-wide keyword) or an overridden string is cascaded as before.
- **Change, the matching.** `CascadeData` keeps the eager pseudo-elements
  that its rules name (`eager_pseudos_with_rules`: normal, `:host`,
  `::slotted()` and `::part()` rules), set as each rule is added and cleared
  with the rules. `Stylist::eager_pseudos_with_rules` joins those of the
  user-agent, user and author data and of each shadow tree whose rules reach
  the element. `resolve_style` matches only the pseudo-elements named there
  and those with an animation rule of their own.
- **What does not change.** Which pseudo-elements get a style, except one:
  a `::before` or `::after` with no `content` whose `display` depends on the
  inherited style was kept, though it generates nothing, and is now dropped.
  A resolver made with `PseudoElementResolution::Force`, which an embedder's
  `getComputedStyle` uses, skips no cascade.
- **Checked mode.** In builds with debug assertions, and with the feature
  `keep-old-style-checked`, a dropped pseudo-element is cascaded and must
  have a `content` that generates nothing (a mismatch is reported through
  `keep_old_style::checked`).
- **Spots.** `style/style_resolver.rs` (`content_generates_nothing`,
  `resolve_style`, `resolve_pseudo_style`, `check_generates_nothing`, its
  tests); `style/stylist.rs` (`CascadeData::eager_pseudos_with_rules`,
  `Stylist::eager_pseudos_with_rules`).
- **Fork tests.** `style_resolver::eager_pseudo_skip_tests`: no `content`,
  `none` and `normal` in user-agent and author rules, important ones
  included, generate nothing; twelve other values, overridden by order or by
  importance or not, and `all`, are left to the cascade.
- **Viper proof.** `viper-style`'s `cascade`
  `fork_patches::eager_pseudo_skip`: under a reset sheet only a `::before`
  with content generates a box; a dropped one answers a read on demand with
  its rules' values, and `::marker` answers as before; a rule added later
  generates the box and changes the read. Viper #6784 also compared every
  computed style and every generated `::before` and `::after` of three
  corpus pages.
- **Commands.** `cargo test -p stylo --features servo --lib eager_pseudo`.
- **Upstream.** Not offered: upstream's AI usage policy forbids
  LLM-written code and prose. Viper's own; no upstream report.

## Patch `has-compound-state-reset`

- **Problem.** `RelativeSelectorDependencyCollector::visit_whole_selector`
  visits a `:has()` argument's compounds right to left and files each under
  an id, a class, an attribute name or a state it requires, or, when it has
  none (`added_entry` is unset), under its type or `*`. It reset
  `compound_state` for each compound but not `compound_state_attributes`,
  made once per relative selector. So once a compound was filed,
  `added_entry` stayed set and a compound to its left with a type alone, or
  none, was filed nowhere; the tree-structural states noted for a compound
  were also filed again for those to its left. An inserted or removed element
  that only such a compound matches (`section` in `div:has(section ~ .c)` or
  `div:has(+ section .c)`) then restyled no anchor.
- **Change.** `compound_state_attributes` is reset with `compound_state`, as
  `SelectorDependencyCollector` does for its own.
- **Spots.** `style/invalidation/element/invalidation_map.rs`
  (`visit_whole_selector`).
- **Fork tests.** `has_compound_state_reset_tests`: the entries filed for a
  type or `*` left of a class, two types left of a class, a class or a type
  left of `:first-child`, and compounds that have their own key.
- **Viper proof.** `viper-style`'s `cascade`
  `fork_patches::has_compound_state`, and the three shapes in
  `cascade_properties`.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** A backport of `a971ee94` (2026-11-09), which came after
  `v0.22.0`; nothing to offer. The next base that holds it retires this
  patch.

## Patch `has-next-sibling-stand-in`

- **Problem.** `OptimizationContext::can_be_ignored` drops an inserted
  element's dependency when a sibling matches the same compound, with all to
  its left, and so already gave the `:has()` its match. It takes the previous
  sibling or, without one, the next. A compound with `~` or `+` to its right
  needs something after the element, and the next sibling is that something,
  or before it: in `:has(.a ~ .c)` a lone `.a.c` matches `.a` but follows no
  `.a`, so an `.a` inserted before it makes a match no sibling had.
- **Change.** For such a compound, no dependency is dropped when the element
  has no previous sibling.
- **The other stand-ins, checked.** A previous sibling under `~` or `+`: it
  and all to its left were there before, what follows the element followed it
  (`~`), and what the element is now next to it was next to (`+`). The next
  sibling under the rightmost compound: it needs nothing after it, and a match
  the element itself gave it is the dependency of a compound further left. A
  compound with a descendant or child combinator to its right: the walk of the
  inserted subtree collects what is below. An append: nothing follows.
- **Spots.** `style/invalidation/element/relative_selector.rs`
  (`can_be_ignored`).
- **Fork tests.** None: the walk needs a DOM and a restyle, which the Viper
  proofs give.
- **Viper proof.** `viper-style`'s `cascade`
  `fork_patches::has_compound_state`, `cascade_properties`
  `an_element_inserted_before_its_stand_in_restyles_the_has_anchor`, and four
  such selectors among its random rules.
- **Commands.** `cargo test -p stylo --features servo --lib`.
- **Upstream.** Generic, and upstream's main has the same code
  (2026-12-25), so a candidate; a draft goes to the Viper owner first.

## Patch `container-query-dependencies`

- **Problem.** Four gaps in what a container query's readers follow
  (Viper #6924).
  - `StyleResolverForElement::match_pseudo` dropped the matching flags when
    no rule matched, and an element's own flags never held its
    pseudo-elements'. So a `::before` that only a container query
    generates left nothing to say that the element reads a container, and
    never appeared when the container's size arrived or changed.
  - A `style()` query compared values with `==`, which tells a value that
    came through `attr()` from the same value written out (the cascade
    needs that), so `--x: attr(data-y)` never equalled `style(--x: "1")`.
  - Elements that share a style through the sharing cache shared their
    pseudo-elements' styles too, though a size container answers the
    queries and units of its own pseudo-elements and two siblings of the
    same rules may differ in size.
  - Any change of a container's custom properties matched every reader
    below it again, also when no query reads the changed property.
- **Change.** The flags of every eager pseudo-element's matching are
  gathered in the resolver and stored as two `ElementDataFlags`, which
  `ElementData::pseudo_matching_flags` gives an embedder; a cascade without
  a match keeps them. `ElementData::pseudos_read_own_size` keeps such a
  container out of the sharing cache's answers. `Value::same_value`
  compares without the taint, for `style()` queries alone.
  `StyleSystemOptions::style_query_properties`
  takes the custom properties that the document's `style()` queries read
  (`CascadeData::collect_style_query_properties`); a change that touches
  none of them hints no child. A range, or a value with `attr()`, `env()`
  or a fallback, counts as reading any property. `None`, the default,
  keeps upstream's behaviour.
- **Spots.** `style/style_resolver.rs` (`ResolvedElementStyles`,
  `match_pseudo`, `resolve_style`); `style/data.rs` (`ElementDataFlags`,
  `share_styles`, `set_styles`, `pseudo_matching_flags`,
  `pseudos_read_own_size`); `style/sharing/mod.rs` (`test_candidate`);
  `style/sample_values.rs`; `style/properties_and_values/value.rs`
  (`same_value`); `style/queries/condition.rs` (`same_values` and
  `collect_custom_properties`); `style/stylesheets/container_rule.rs`
  (`StyleQueryProperties`); `style/stylist.rs`; `style/context.rs`;
  `style/matching.rs` (`accumulate_damage_for`).
- **Viper proof.** `viper-style`'s `cascade` `style_queries` and
  `containers` (each case against a restyle from scratch, the unread
  property counted, siblings of different sizes), and `viper-layout`'s
  `incremental`
  `containers::a_before_only_a_size_query_generates_has_its_box_at_once`.
- **Upstream.** Not offered: upstream's AI usage policy forbids
  LLM-written code and prose. Viper's own; no upstream report.

## Patch `shorthand-early-out`

- **Problem.** `PropertyDeclarationBlock::to_css` follows CSSOM's
  "serialize a CSS declaration block". For each declaration it tries every
  shorthand the longhand maps to, and a shorthand counts only when the block
  declares all its longhands. Upstream collected the shorthand's longhands
  into a set, asking each whether it is enabled, before it compared the set
  with the block. Nearly every longhand maps to `all`, so each serialization
  of any block did that for the hundreds of longhands of `all`, once. A
  script that writes `element.style` serializes the block at each write:
  Viper #6673 measured 1.8 us of a 5.8 us write of `color` there.
- **Change.** `all_longhands_of` collects the set and stops at the first
  longhand the block does not declare. The longhands come from the same
  `ShorthandId::longhands`, so the legacy shorthands and `all` are answered
  as before, and a held shorthand gets the same set.
- **Spots.** `style/properties/declaration_block.rs` (`all_longhands_of`,
  its call in `to_css`).
- **Fork tests.** `shorthand_early_out_tests`: for every shorthand, `all`
  and the legacy ones included, a block of all its longhands holds it with
  the whole set, and a block without the first, the middle or the last one
  does not, as the full comparison says.
- **Viper proof.** `viper-style`'s `cascade`
  `fork_patches::shorthand_early_out` (the serializations of blocks over
  every shorthand, `all`, custom properties and mixed importance, recorded
  before the patch).
- **Commands.** `cargo test -p stylo --features servo --lib shorthand_early_out`.
- **Upstream.** Not offered: upstream's AI usage policy forbids
  LLM-written code and prose. Viper's own; no upstream report.

## Patch `keyframes-display`

- **Problem.** CSS Display 4, "Animating and Interpolating display", makes
  `display` animate discretely, and between `none` and another value every
  progress inside `(0, 1)` gives the other value. CSS Animations 2, "Owning
  element", ends an element's animations at `display: none` only when it
  computes to `none` without the Animations and Transitions origins too, and
  starts them when an element that computed so is displayed. A servo build
  dropped `display` from `@keyframes` twice, in the property set of
  `KeyframesAnimation` (behind the preference
  `layout.css.display-animations.enabled`, off by default) and, always, in
  `IntermediateComputedKeyframe::update_from_step`, whose comment calls it
  "only animatable from SMIL". So a keyframed `display: none` on an element
  or a `::before` never hid it (Viper #7003).
- **Change.**
  - The preference is on, and `update_from_step` keeps `display`. The same
    preference takes `Animate for Display` from a flip at the half to the
    rule above. It gates nothing else in a servo build.
  - `ElementAnimationSet::underlying_display_none` records, with the
    underlying values, whether the element is `display: none` without
    animations and transitions. The embedder ends the animations by it, and
    tells by `Animation::animates` one whose own fill hides its element.
  - `update_animations_for_new_style` takes whether animations may start: not
    on an element that is `display: none` without them and was so before the
    restyle. An element displayed until then may start the animation that
    keeps it displayed. `cancel_css_animations` runs before the start on an
    element displayed again, so that an animation that ended meanwhile does
    not stand for its entry.
  - `eager_pseudo_is_definitely_not_generated` keeps a `::before` or
    `::after` that computes to `display: none` while its rules hold an
    animations or transitions level, or its style names animations: the
    traversal cancels the animations of a pseudo-element without a style, and
    starts none there.
  - `update_from_other` keeps an infinite animation's completed iterations,
    as it does a finite one's: `started_at` stays that of the current
    iteration, so the animation's time fell back at every update, and one
    follows each change from or to `display: none`.
- **Not changed.** `update_transitions_for_new_style` still ends an element's
  transitions when its new style is `display: none`, so a transition of
  `display` to `none` starts none.
- **Spots.** `stylo_static_prefs/preferences.toml`;
  `style/servo/animation.rs` (`animates`, `update_from_step`,
  `update_from_other`,
  `ElementAnimationSet`, `update_underlying_values`,
  `cancel_css_animations`, `update_animations_for_new_style`);
  `style/matching.rs`
  (`process_animations_for_style`); `style/style_resolver.rs`
  (`eager_pseudo_is_definitely_not_generated`).
- **Fork tests.** `keyframes_display_tests`: `none` is held only at its own
  end, both ways, and filled; two shown values flip at the half; an update
  keeps an infinite animation's iterations.
- **Viper proof.** `viper-style`'s
  `animation::updates::tests::keyframes_display`: elements and `::before`s
  hidden, filled and shown again, an animation that keeps an element
  displayed, the animations below a hidden element, and script's.
- **Commands.** `cargo test -p stylo --features servo --lib keyframes_display`.
- **Upstream.** Not offered: upstream's AI usage policy forbids LLM-written
  code and prose. Upstream's main has the same two checks (2026-12-23). No
  upstream report.

## Patch `slotted-pseudo-elements`

- **Problem.** CSS Shadow 1 section 3.2.4: "The `::slotted()` pseudo-element
  can be followed by a tree-abiding pseudo-element, like
  `::slotted()::before`". `parse_one_simple_selector` asks the
  pseudo-element's `valid_after_slotted`, which `style/gecko` overrides with
  its `IS_TREE_ABIDING` flag and `style/servo` did not, so in a servo build
  no pseudo-element followed `::slotted()` and the whole rule was invalid
  (Viper #7028).
- **Change.** The servo half answers it by name.
  - Yes: `::before`, `::after`, `::marker` and `::placeholder` (CSS
    Pseudo-Elements 4 section 4); `::file-selector-button` and
    `::details-content` (section 5: "Element-backed pseudo-elements are
    always tree-abiding"); and, as fully styleable pseudo-elements are a
    subset of the tree-abiding ones, `::backdrop` (CSS Positioned Layout 4),
    `::scroll-marker`, `::scroll-marker-group` and `::scroll-button()` (CSS
    Overflow 5), `::picker-icon`, `::checkmark` and the three `::slider-`
    parts (CSS Forms 1); `::view-transition` (CSS View Transitions 1), which
    no slotted element has; and `::picker()`, of which CSS Forms 1 says
    neither, as WPT's css-shadow/slotted-parsing.html has it.
  - No: `::first-line`, `::first-letter` and the highlights, which are not
    in the box tree; `::column` and `::color-swatch`, which no specification
    calls tree-abiding; the servo build's own; and an embedder's names
    (`Registered`, `Unmatched`), of which the parser knows nothing.
- **Not changed.** What follows the pseudo-element: no pseudo-class does
  after `::slotted()`, as upstream has it in both halves.
- **Spots.** `style/servo/selector_parser.rs` (`valid_after_slotted`).
- **Fork tests.** `slotted_pseudo_elements_tests`: the names that follow
  `::slotted()` and serialize as written, those that do not, and the variants
  only an embedder's names build.
- **Viper proof.** `viper-style`'s `cascade` `fork_patches::slotted_pseudos`:
  such rules style and generate the pseudo-elements of slotted elements, and
  follow class, slot and sheet changes.
- **Commands.** `cargo test -p stylo --features servo --lib slotted`.
- **Upstream.** Not offered: upstream's AI usage policy forbids LLM-written
  code and prose. Upstream's main has the same default (2026-12-27). No
  upstream report.

## Patch `lazy-declaration-blocks`

- **Problem.** A sheet's parse builds the declarations of every style
  rule, but most style rules of a page's sheets never match an element: on
  Viper's measured pages 59 to 94% of them (Viper #5771, CSS step 0b). The
  parse and the memory those blocks take are spent for nothing; Viper's
  #6556 measured this patch's sheet parse at 0.44 to 0.73 of the eager
  parse's instructions on 14 pages.
- **Change.** The two `from_str_with_options` take the text as a
  `SourceText`: `Plain(&str)` parses as upstream, `Shared(&Arc<str>)` is the
  embedder's opt-in. When the text is shared and the parse has no error
  reporter and no sanitization,
  `NestedRuleParser::parse_block` skims a style rule's block: its top-level
  tokens up to the closing brace. A block with no `:` at top level becomes
  an empty block; one with a curly-bracket block or an at-keyword at top
  level (a nested rule, an at-rule, a custom property holding braces)
  parses eagerly, as upstream; any other becomes a deferred block, holding
  its byte range of the shared text (one share for all of a sheet's blocks,
  held with the sheet's origin, URL data, parsing mode, quirks mode,
  namespaces and options, so a block never reads its sheet again), the rule's
  nesting context and the nested-block allowance the eager parse had left
  (cssparser's limit of 75 less the block's depth, which `nest_for_rule`
  tracks). `PropertyDeclarationBlock` keeps its declarations in a
  `OnceLock`: the first read through `&self` parses the range with
  `parse_property_declaration_list` and drops the block's share of the
  text; a write parses first; `clear` drops the text unparsed; a copy of a
  deferred block (a sheet's deep clone) stays deferred on the same text. Since a
  block with no nested rule or at-rule holds declarations and invalid
  items only, and the two parsers drop an invalid item alike, the parsed
  block equals the eager one. `CascadeData`'s declaration count reads
  `declaration_count_hint`, which does not parse.
  An embedder may ask every rule of a sheet for one property (Viper asks
  whether any declares a transition), which would parse them all:
  `may_declare` looks up the name before each `:` of a deferred block's text,
  through shorthands (`all` included), aliases and the parse options' internal
  longhands. It is never wrongly `false`: an escape anywhere, or a comment
  before a `:`, says `true`, and so do an invalid value and a name in a
  string, which only cost a parse.
- **Spots.** `style/properties/declaration_block/deferred.rs` (new, with
  its tests); `style/properties/declaration_block.rs` (the block's fields
  move into `ParsedDeclarations`, read through `parsed()` and written through
  `parsed_mut()`; `deferred`, `is_deferred`, `declaration_count_hint`,
  `may_declare`);
  `style/stylesheets/rule_parser.rs` (`TopLevelRuleParser::deferred`,
  `defer_style_block`, the depth count in `nest_for_rule`);
  `style/stylesheets/stylesheet.rs` (`SourceText`, the parse's deferral state);
  `style/stylesheets/mod.rs` (an inserted rule parses eagerly);
  `style/stylesheets/parse_options.rs` (its tests' calls); `style/stylist.rs`
  (the declaration count).
- **Size.** 558 lines, comments included, over the 100-line target: most are
  the module's documentation, the skim, and the block's
  reads and writes moved behind `parsed()` and `parsed_mut()`, one line
  each, covered by the marker on the struct.
- **Limits.** The sheet's use counters do not count a deferred block's
  properties, so an embedder that reads them parses plain text. Before
  its read, a deferred block's declaration count is the number of
  declarations its text names, before shorthands expand.
- **Fork tests.** `properties::declaration_block::deferred::tests`: each
  block of a corpus (shorthands, `!important`, overrides, custom properties
  and `var()`, URLs, invalid declarations, empty and comment-only blocks,
  group rules, a nested rule) read from a deferring parse equals the eager
  parse's by value and serialization, the expected blocks were deferred,
  and each read drops its text; values nested across the block limit
  parse alike under enclosing rules; counting and clearing a deferred
  block parse nothing; a deferred block's copy stays deferred; threads
  reading a deferred block at once agree; a deferring sheet and its copy
  hold one share of the text until their last
  block parses; a parse with an error reporter, or of plain text, defers
  nothing; `may_declare` on names in every spelling, and on every property's
  own name for each longhand it declares, before and after the parse.
- **Viper proof.** `viper-style`'s `cascade::document::lazy_blocks_tests`:
  a first styling parses the rules that match and no other; a late parse
  gives what an eager one gives, in both quirks modes; a sheet copied by a
  CSSOM write and its original read right in either order; the text's share
  ends with the last unread rule; nothing in the crate reads use counters.
- **Commands.** `cargo test -p stylo --features servo --lib deferred`.
- **Upstream.** Not offered: upstream's AI usage policy forbids
  LLM-written code and prose. Viper's own; no upstream report.

## Patch `invalidation-sibling-marks`

- **Problem.** `matches_complex_selector_internal` flags the parent of an
  element with `HAS_SLOW_SELECTOR_LATER_SIBLINGS` once it tries a sibling
  combinator, "even if we don't match". An embedder restyles the later
  siblings of an inserted element only under a flagged parent. Two paths
  left the flag out (Viper #7410):
  - `StateAndAttrInvalidationProcessor` matched with `NeedsSelectorFlags::No`.
    Under `.a + .b`, an element given the class `b` with no `.a` before it
    matches neither before nor after, so it is not restyled and nothing else
    flags its parent. An `.a` inserted before it then restyled nothing.
  - Under `.x .a + .b`, `selector_may_match` rejects the rule for a `.b`
    below no `.x`, before the flag. Once an ancestor is given the class `x`,
    the walk below it looks for an `.a` and goes on to its next sibling;
    without an `.a` it touched no `.b`.
- **Change.**
  - `StateAndAttrInvalidationProcessor` matches with flags.
    `ElementWrapper::apply_selector_flags`, which asserted that no
    invalidation asks for them, does nothing: what an element matched before
    its change is not what it depends on now.
  - `TreeStyleInvalidator::process_invalidation` calls the new
    `selectors::matching::apply_sibling_flags_from` before it matches a
    compound. Where a sibling combinator follows that compound, it flags the
    parent of an element that matches the compound to the right, and goes on
    through a chain (`.a + .c + .b`).
- **Not changed.** The filter of ancestors: stopped at a sibling combinator it
  is right too, but it then flags the parents of elements with no such
  ancestor, and restyled over three times as many elements on two of
  Viper's measured pages. The other invalidation processors keep
  `NeedsSelectorFlags::No`, under which `apply_sibling_flags_from` returns at
  once.
- **Spots.** `selectors/matching.rs` (`apply_sibling_flags_from`),
  `style/invalidation/element/state_and_attributes.rs`
  (`StateAndAttrInvalidationProcessor::new`),
  `style/invalidation/element/invalidator.rs` (`process_invalidation`),
  `style/invalidation/element/element_wrapper.rs` (`apply_selector_flags`).
- **Fork tests.** None: the case needs a DOM and two restyles.
- **Viper proof.** `viper-style`'s `cascade` `fork_patches::sibling_marks`
  (sibling rules after a class change of the element or of an ancestor,
  chains, `:empty`), and `child_list_properties`, whose random list changes
  include class changes.
- **Commands.** `cargo test -p viper-style --test cascade sibling_marks`, in
  Viper.
- **Upstream.** Viper's own; no upstream report. Upstream's AI usage policy
  forbids LLM-written code and prose.

## Patch `layout-parent-writing-mode`

- **Problem.** `StyleAdjuster::adjust_for_writing_mode` turns an inline box
  into an `inline-block` when its `writing-mode` differs from its layout
  parent's, the nearest ancestor that is not `display: contents`. A restyle
  reaches the box through its parent. When the parent is a
  `display: contents` element (a slot too) with a `writing-mode` of its own,
  its style can stay equal while the layout parent's `writing-mode` changes,
  and the cascade stopped there (Viper #7376). Two changes do that:
  - an element outside it changes `writing-mode`;
  - an element between turns to or from `display: contents`, which makes
    another element the layout parent.

  The box then kept the `display` of its old layout parent. A flex or grid
  container passes such a parent already, as the flag
  `DISPLAY_CONTENTS_IN_ITEM_CONTAINER` makes the parent's style differ.
- **Change.** `finish_restyle` hints the whole subtree for a recascade when
  the element's `writing-mode` changed, or when it became or stopped being
  `display: contents` (`layout_parent_writing_mode_changed`).
- **Not changed.** Other elements pay two comparisons of their old and new
  style. Marking the inline boxes instead (`USES_FONT_OR_WM_RELATIVE_UNITS`)
  covers the first change alone, and recascades them at every font size
  change around them.
- **Spots.** `style/matching.rs` (`finish_restyle`,
  `layout_parent_writing_mode_changed`).
- **Fork tests.** None: the case needs a DOM and two restyles.
- **Viper proof.** `viper-style`'s `cascade` `keep_old_style` tests of a
  layout parent's `writing-mode`, for a `display: contents` element and a
  slot, with and without a rematch of the child.
- **Commands.** `cargo test -p viper-style --test cascade keep_old_style`, in
  Viper.
- **Upstream.** Viper's own; no upstream report. Upstream's AI usage policy
  forbids LLM-written code and prose.

## Patch `sheet-attribute-keys`

- **Problem.** `StylesheetInvalidationSet::collect_invalidations` keys each
  selector of a sheet that enters or leaves on an id, a class or a tag, and
  ignores attributes. A selector of attributes alone has no key, so the set
  names the whole document and every element is matched again. Component
  libraries write whole sheets so. On a page measured for Viper #6888 all 35
  selectors of a drawer library's sheet have no key, and no element carries an
  attribute they need; the sheet matched 1,182 elements again, in 9.5 ms.
- **Change.** `scan_component` takes an attribute selector's name as the key
  of a compound in which nothing else is one, and files it as a local name
  (`Invalidation::LocalName`, as written and in lower case): in the buckets,
  and in the pairs of `sheet-ancestor-subject` as the ancestor's or the
  subject's key. The set notes that it holds such a key (`attribute_keys`);
  only then does the walk look up, beside the element's local name, every
  attribute name it carries and every one its snapshot marks changed. One
  map for both keeps the patch small: no new map, key type or generic code.
  On that page the pass matches 1 to 4 elements, in 3.3 ms.
- **Why it is exact.** An element a compound matches carries every attribute
  the compound names, outside `:not()` and the other selector lists, which
  are not scanned. An attribute removed in the same batch as the rule is
  among the snapshot's changed ones, whose names an embedder that folds the
  case of names must give in lower case too, as `each_attr_name` does.
- **Never wider than before.** A tag replaces an attribute as the key, as a
  class or an id does, so a selector upstream keys keeps that key; it only
  gains a subject or an ancestor to pair with.
- **One name for two things.** An element and an attribute of one name
  (`title`, `label`) share a key, so in a set that keys on an attribute an
  element may restyle for nothing, as `<title>` does for `[title]`. None is
  missed. Upstream restyled the whole document for such a set, but for one
  whose only attribute keys are a pair's subjects (`.a [title]`).
- **Unchanged.** A compound of no attribute, id, class or tag (`*`, `:root`),
  keys inside `:is()`, `:where()`, `:not()` and `:host()`, and full
  invalidations.
- **Spots.** `style/invalidation/stylesheets.rs` (`attribute_keys`,
  `process_invalidations_in_subtree`, `scan_component`,
  `collect_invalidations`).
- **Fork tests.** `invalidation::stylesheets::sheet_attribute_keys_tests`:
  the key of each kind of attribute selector, attributes in pairs, the keys
  upstream finds kept, which sets look up attributes, and selectors with no
  key.
- **Viper proof.** `cascade fork_patches::attribute_keys`: an attribute as
  the subject and as the ancestor, present and absent, removed in the same
  batch as the rule, names in another case, and a sheet that enters and
  leaves. Each restyle equals a restyle from scratch. `cascade_properties`
  adds attribute selectors to its grammar.
- **Commands.** `cargo test -p stylo --features servo --lib
  sheet_attribute_keys`.
- **Upstream.** Not offered: upstream's AI usage policy forbids
  LLM-written code and prose. Viper's own; no upstream report.

## Patch `empty-value-equal`

- **Problem.** `VariableValue::eq` compares two texts through the C library's
  `memcmp`, with no bytes too. An empty `String`'s pointer is dangling. On
  x86-64 processors with AVX-512, glibc's `memcmp` loads from it under an
  all-zero mask, and the processor suppresses the fault slowly: about 93 ns
  with two such pointers, against 2 ns with mapped ones. A page whose sheets
  hold many properties with no value (`--x: ;`) compares them for each element
  it restyles: about 460,000 times in one load of a page measured for Viper
  #7690.
- **Change.** The lengths are compared first, and the bytes only when there are
  any.
- **Unchanged.** Which values are equal.
- **Spots.** `style/custom_properties.rs` (`VariableValue::eq`).
- **Fork tests.** `custom_properties::empty_value_equal_tests`: empty and other
  texts, and an empty text that has room.
- **Viper proof.** `cascade fork_patches::empty_values`: a property with no
  value that gains one, loses it and stays, each as a restyle from scratch.
- **Commands.** `cargo test -p stylo --features servo --lib empty_value_equal`.
- **Upstream.** Not offered: upstream's AI usage policy forbids LLM-written
  code and prose. Viper's own; no upstream report.

## Retired patches

Patches that left this branch. Their code is gone from the branch head;
the commits that carried them stay, as every pinned commit does.

| Id | Retired by (Viper task) | Why | Last pinned commit carrying it | Replaced by |
| --- | --- | --- | --- | --- |
| `chrome-attr-s-flag` | STY-FORK-1 | It made servo's `SelectorParser` refuse the `s` attribute flag in every sheet; whether a sheet accepts the flag is now the embedder's choice, per parse | `c4343e2a` | `stylesheet-parse-options` (`attribute_s_flag: false` gives its answer) |
| `chrome-value-parsing` | STY-FORK-2 | It hard-coded Chrome 154's extra spellings and refusals in servo builds through the derives; they are now the embedder's lists, per parse, and the standard parts are their own patches | `36cc25a7` | `value-grammar-options` (the lists; Chrome's are the Chrome 154 provider's) and `servo-scripting-media-feature` |
| `chrome-selector-names` | STY-FORK-3b | It hard-coded Chrome 154's pseudo-class and pseudo-element names, argument grammars and author-sheet refusals as servo's answers without a hook; they are now an embedder's `SelectorNames`, per parse | `592db556` | `selector-names-hook` (Viper's Basic table, or Chrome 154's in the Chrome 154 provider) |
| `chrome-after-pseudo-element` | STY-FORK-3b | Its `stylo` half hard-coded Chrome 154's table of what may follow each pseudo-element as servo's answer without a hook; its generic `selectors` half stays | `592db556` | `selectors-after-pseudo-element-hook` (the two `Parser` hooks) and `selector-names-hook` (`valid_after`) |
| `var-parse-memo` | STYLE-TRAVERSAL-COST-1 (its revert, Viper #6123) | Its memo was emptied at each traversal's start, so up to 4,096 parsed outcomes and the URL data they hold stayed resident between traversals: Viper's article capture PSS rose about 1 MiB after the move (Viper #5963's merge round); a re-land empties it at each traversal's end | `b9f9097c` | none yet |
| `custom-map-reuse` | STYLE-TRAVERSAL-COST-1 (its revert, Viper #6123) | Reverted with `var-parse-memo`, as the one fork move it came in | `b9f9097c` | none yet |
| `thread-cache-miri-root` | STYLE-THREAD-CACHES-IDLE-1 | It registered the two leaked per-thread caches with Miri as static roots so that Miri's leak check passed; `thread-cache-release` frees them (at a thread's exit and at an embedder's idle release), so nothing is left to exempt | `3dc125a3` | `thread-cache-release` |

## Rebase procedure (fork side)

Viper's ADR 0017 holds the whole procedure; these are its fork-side steps.

1. **Trigger.** A new Stylo release tag; a security or soundness fix may
   trigger one earlier.
2. **Verify the base** of every crate Viper takes from the fork: the
   published `.crate` SHA-256 against the crates.io index, its
   `.cargo_vcs_info.json` naming the tag commit and the right
   `path_in_vcs`, and its unpacked sources identical to that directory of
   the commit, apart from the files generated at packaging time. Record the
   result in the "Base" section.
3. **Create the branch** `viper/stylo-<version>` at the tag commit and
   cherry-pick the patch commits in ledger order, keeping the markers. A
   patch that upstream made unnecessary is retired: its row moves to a
   "Retired" table with the upstream commit, and its Viper proof must still
   pass without it. A patch that no longer applies is reworked as a new
   commit with the same id.
4. **Test.** `cargo test` for every patched crate (servo feature), Miri on
   `servo_arc` under both models, and each patch's fork tests. Update this
   file: base, ledger and rebase log, with conflicts and effort in hours.
5. **Review.** An independent review of
   `git range-diff <old base>..<old pin> <new base>..<new pin>`.
6. **Push the new branch.** Never force-push; never delete a branch that
   holds a commit any Viper revision pins.

## Rebase log

| Date | From → to | Patches carried / retired | Conflicts | Effort (hours) | Reviewer | Viper PR |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-10-11 | `viper/servo-arc-provenance` (`7a13cd06`) → `viper/stylo-0.22.0` | `servo-arc-provenance` carried by branching at `7a13cd06`, hashes unchanged; none retired | none | 0 | the review of Viper PR #43 | #43 |
| 2026-10-12 | dry run: `viper/stylo-0.22.0` (`839e3e03`) → upstream `main` `c81cd9c7` (183 commits after `v0.22.0`; no 0.23.0 published), scratch branch `dry-run/stylo-main-2026-10-12` at `c15f00e5`, not pinned | all 10 patches carried; `chrome-prefs` loses its `layout.grid.enabled` line (upstream removed the preference, grid is always on); none retired | 4, resolved by hand: `servo_arc/lib.rs` (`ArcBorrow::ptr_eq`, upstream's clippy change), `selectors/parser.rs` (the test parser: upstream's `parse_non_ts_pseudo_class` now takes `&str`, which Viper's `selectors::Parser` implementation must follow), `style/dom_apis.rs` (`select_name`'s call and result changed), `stylo_static_prefs/preferences.toml` (the grid preference); `style/values/specified/box.rs` merged again by hand after a wrong end-of-file merge. Fork tests: `servo_arc` 17, `selectors` 16, `stylo` 12, `stylo_traits` 1 and `stylo_static_prefs` 1 pass; Miri on `servo_arc` (17 tests) passes both models; Viper was not built against it | 0.5 | the review of Viper V10a part 4 | V10a part 4 |
