#!/usr/bin/env python3
"""Tests for scripts/check_claims.py, on small fixtures (never the real README).

Run from anywhere: python3 scripts/test_check_claims.py

One positive control (a clean fixture passes) and one negative control per way
the script is meant to fail (P13 rule 4): a check that cannot fail proves
nothing. Standard library only.
"""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check_claims  # noqa: E402

README = "# Demo\n\nIt stores one thing. Install it with cargo.\n"
RUST = "#[test]\nfn stores_one_thing() {}\n"
HEADER = "| id | claim | where | test | last passed |\n|---|---|---|---|---|\n"
NOT_HEADER = "| sentence | reason |\n|---|---|\n"
UNBACKED_HEADER = "| sentence | why no test backs it | follow-up |\n|---|---|---|\n"
CLAIM = "| C-1 | It stores one thing. | README.md | engine/tests/demo.rs::stores_one_thing | 2026-12-20 |\n"
NOT_CLAIM = "| Demo | heading |\n| Install it with cargo. | an instruction |\n"


def claims_md(claims=CLAIM, not_claims=NOT_CLAIM, unbacked=None):
    text = f"# Claims\n\n## Claims\n\n{HEADER}{claims}\n## Not claims\n\n{NOT_HEADER}{not_claims}"
    if unbacked is not None:
        text += f"\n## Unbacked\n\n{UNBACKED_HEADER}{unbacked}"
    return text


class Fixture(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.root = Path(self._tmp.name)

    def write(self, readme=README, claims=None, rust=RUST):
        (self.root / "README.md").write_text(readme, encoding="utf-8")
        (self.root / "docs").mkdir(exist_ok=True)
        (self.root / "docs" / "claims.md").write_text(claims or claims_md(), encoding="utf-8")
        if rust is not None:
            (self.root / "engine" / "tests").mkdir(parents=True, exist_ok=True)
            (self.root / "engine" / "tests" / "demo.rs").write_text(rust, encoding="utf-8")

    def errors(self, **kwargs):
        self.write(**kwargs)
        return check_claims.check(self.root).errors

    def assertFails(self, *needles, **kwargs):
        errors = self.errors(**kwargs)
        self.assertTrue(errors, "the check passed but should have failed")
        text = "\n".join(errors)
        for needle in needles:
            self.assertIn(needle, text)

    def cli(self, *args):
        return subprocess.run(
            [sys.executable, "-B", str(HERE / "check_claims.py"), "--root", str(self.root), *args],
            capture_output=True, text=True)


class Controls(Fixture):
    def test_a_clean_fixture_passes(self):
        self.write()
        self.assertEqual(check_claims.check(self.root), ([], [], 1, 2, 0, 3))
        done = self.cli()
        self.assertEqual(done.returncode, 0, done.stdout)
        self.assertEqual(done.stdout.strip(), "ok: 1 claims, 2 not-claims, 0 unbacked, 3 README sentences checked")

    def test_a_readme_sentence_with_no_row_fails(self):
        readme = README + "\nIt also deletes everything.\n"
        self.assertFails("README.md:5", "It also deletes everything.", readme=readme)
        done = self.cli()
        self.assertEqual(done.returncode, 1)
        self.assertIn("It also deletes everything.", done.stdout)

    def test_a_row_naming_a_test_fn_that_does_not_exist_fails(self):
        claims = claims_md(CLAIM.replace("stores_one_thing", "stores_two_things"))
        self.assertFails("has no fn stores_two_things", claims=claims)
        self.assertEqual(self.cli().returncode, 1)

    def test_a_row_naming_a_missing_file_fails(self):
        claims = claims_md(CLAIM.replace("demo.rs", "gone.rs"))
        self.assertFails("engine/tests/gone.rs does not exist", claims=claims)

    def test_a_claim_row_whose_sentence_left_the_readme_fails(self):
        self.assertFails("C-1 is stale", readme="# Demo\n\nInstall it with cargo. Nothing else.\n",
                         claims=claims_md(not_claims=NOT_CLAIM + "| Nothing else. | filler |\n"))

    def test_a_not_claim_row_whose_sentence_left_the_readme_fails(self):
        self.assertFails("not-claim is stale", claims=claims_md(not_claims=NOT_CLAIM + "| Gone. | old |\n"))

    def test_a_check_that_sees_no_sentence_fails(self):
        self.assertFails("no sentences found", readme="```\ncode only\n```\n")


class Rows(Fixture):
    def test_a_row_with_no_test_fails(self):
        self.assertFails("C-1 names no test", claims=claims_md(CLAIM.replace("engine/tests/demo.rs::stores_one_thing", "")))

    def test_several_tests_in_one_cell_are_each_checked(self):
        two = CLAIM.replace("stores_one_thing |", "stores_one_thing<br>engine/tests/demo.rs::nope |")
        self.assertFails("has no fn nope", claims=claims_md(two))

    def test_a_canary_reference_is_checked_for_its_form_only(self):
        good = CLAIM.replace("engine/tests/demo.rs::stores_one_thing", "canary:some-owner/some-repo@fc67bd6")
        self.assertEqual(self.errors(claims=claims_md(good)), [])
        bad = CLAIM.replace("engine/tests/demo.rs::stores_one_thing", "canary:some-owner/some-repo@main")
        self.assertFails("is not engine/<path>.rs::<fn_name> or canary", claims=claims_md(bad))

    def test_a_path_outside_the_repository_fails(self):
        bad = CLAIM.replace("engine/tests/demo.rs", "engine/../../demo.rs")
        self.assertFails("must be a path inside the repository", claims=claims_md(bad))

    def test_a_duplicate_id_fails(self):
        again = CLAIM.replace("It stores one thing.", "Install it with cargo.")
        self.assertFails("duplicate id C-1", claims=claims_md(CLAIM + again, ""))

    def test_a_badly_formed_date_fails(self):
        for bad in ("2026-13-40", "20-12-2026", "20261220", "today", ""):
            with self.subTest(date=bad):
                self.assertFails("is not a YYYY-MM-DD date", claims=claims_md(CLAIM.replace("2026-12-20", bad)))

    def test_a_sentence_in_both_tables_fails(self):
        self.assertFails("repeats a sentence", claims=claims_md(not_claims=NOT_CLAIM + "| It stores one thing. | oops |\n"))

    def test_where_must_be_the_readme(self):
        self.assertFails("only README.md is checked", claims=claims_md(CLAIM.replace("README.md", "the site")))

    def test_a_not_claim_needs_a_reason(self):
        self.assertFails("needs a sentence and a reason", claims=claims_md(not_claims="| Install it with cargo. |  |\n"))


class RustLookup(Fixture):
    def test_a_helper_that_is_not_a_test_fails(self):
        self.assertFails("not a #[test]", rust="fn stores_one_thing() {}\n")

    def test_an_ignored_test_fails(self):
        for rust in ("#[test]\n#[ignore]\nfn stores_one_thing() {}\n",
                     "#[ignore]\n#[test]\nfn stores_one_thing() {}\n",
                     '#[test]\n#[ignore = "slow"]\nfn stores_one_thing() {}\n'):
            with self.subTest(rust=rust):
                self.assertFails("#[ignore]d", rust=rust)

    def test_the_word_ignore_inside_another_attribute_is_not_an_ignore(self):
        self.assertEqual(self.errors(
            rust='#[test]\n#[should_panic(expected = "ignore me")]\nfn stores_one_thing() {}\n'), [])

    def test_a_test_in_a_comment_does_not_count(self):
        for rust in ("/*\n#[test]\nfn stores_one_thing() {}\n*/\n",
                     "// #[test] fn stores_one_thing() {}\n",
                     "/// #[test]\n/// fn stores_one_thing() {}\n"):
            with self.subTest(rust=rust):
                self.assertFails("has no fn stores_one_thing", rust=rust)

    def test_a_test_in_a_string_does_not_count(self):
        for rust in ('const S: &str = "#[test] fn stores_one_thing() {}";\n',
                     'const S: &str = r#"#[test]\nfn stores_one_thing() {}"#;\n'):
            with self.subTest(rust=rust):
                self.assertFails("has no fn stores_one_thing", rust=rust)

    def test_quotes_slashes_and_chars_before_a_real_test_do_not_hide_it(self):
        rust = ('const U: &str = r#"see "http://x" ok"#;\n'
                "fn q<'a>(c: &'a str) { let _ = ('\"', '\\'', \"//\"); }\n"
                "#[test]\nfn stores_one_thing() {}\n")
        self.assertEqual(self.errors(rust=rust), [])

    def test_a_test_in_a_longer_form_is_found(self):
        for rust in ("#[test]\n// note\n#[should_panic]\nfn stores_one_thing() {}\n",
                     '#[test]\n#[should_panic(\n    expected = "x"\n)]\nfn stores_one_thing() {}\n',
                     "#[test]\n\nfn stores_one_thing() {}\n",
                     "#[test] fn stores_one_thing() {}\n",
                     "#[tokio::test]\npub async fn stores_one_thing() {}\n",
                     "mod a { fn stores_one_thing() {} }\nmod b {\n    #[test]\n    fn stores_one_thing() {}\n}\n"):
            with self.subTest(rust=rust):
                self.assertEqual(self.errors(rust=rust), [])

    def test_an_attribute_that_only_mentions_test_is_not_a_test(self):
        self.assertFails("not a #[test]", rust="#[cfg_attr(test, derive(Debug))]\nfn stores_one_thing() {}\n")


class Reading(Fixture):
    def sentences(self, text):
        return [check_claims.normalise(s) for _, s in check_claims.readme_sentences(text)[0]]

    def test_code_badges_separators_and_rules_are_skipped(self):
        text = ("[![ci](a.svg)](b)\n\n```bash\ncargo build.\n```\n\n| a | b |\n|---|:-:|\n\n---\n\nOne real sentence.\n")
        self.assertEqual(self.sentences(text), ["a", "b", "One real sentence."])

    def test_a_list_item_is_its_own_block_and_a_label_joins_the_next_sentence(self):
        text = "- **Delete.** See below.\n- `due`: print them. Prints\n  nothing.\n"
        self.assertEqual(self.sentences(text), ["Delete. See below.", "due: print them.", "Prints nothing."])

    def test_a_full_stop_before_a_lowercase_word_does_not_cut(self):
        self.assertEqual(self.sentences("Built with Rust 1.98 on v2. then more. Next one.\n"),
                         ["Built with Rust 1.98 on v2. then more.", "Next one."])

    def test_a_bracketed_sentence_is_cut_after_the_bracket(self):
        self.assertEqual(self.sentences("This is the first one. (This is the second one.)\n"),
                         ["This is the first one.", "(This is the second one.)"])

    def test_emphasis_code_links_and_escaped_pipes_compare_equal(self):
        self.write(readme="# Demo\n\nIt runs `event prompt|tool`, a **fast** [link](x.md). Install it with cargo.\n",
                   claims=claims_md("| C-1 | It runs `event prompt\\|tool`, a fast link. | README.md | "
                                    "engine/tests/demo.rs::stores_one_thing | 2026-12-20 |\n"))
        self.assertEqual(check_claims.check(self.root).errors, [])


class Tables(Fixture):
    def test_every_cell_of_a_table_row_is_read_and_the_separator_is_not(self):
        text = "| Feature | Notes |\n|---|:---:|\n| It also deletes everything. | yes |\n"
        self.assertEqual(self.sentences(text), ["Feature", "Notes", "It also deletes everything.", "yes"])

    def test_a_claim_in_a_readme_table_row_with_no_row_fails(self):
        readme = README + "\n| Feature | Notes |\n|---|---|\n| It also deletes everything. | yes |\n"
        self.assertFails("README.md:7", "It also deletes everything.", readme=readme)
        self.assertEqual(self.cli().returncode, 1)

    def test_a_readme_table_passes_once_every_cell_has_a_row(self):
        readme = README + "\n| Feature | Notes |\n|---|---|\n| It also deletes everything. | yes |\n"
        more = (NOT_CLAIM + "| Feature | table header |\n| Notes | table header |\n| yes | a value |\n")
        claim2 = CLAIM + CLAIM.replace("C-1", "C-2").replace("It stores one thing.", "It also deletes everything.")
        self.assertEqual(self.errors(readme=readme, claims=claims_md(claim2, more)), [])

    def sentences(self, text):
        return [check_claims.normalise(s) for _, s in check_claims.readme_sentences(text)[0]]


class Headings(Fixture):
    def sentences(self, text):
        return [check_claims.normalise(s) for _, s in check_claims.readme_sentences(text)[0]]

    def test_a_heading_with_no_row_fails(self):
        self.assertFails("README.md:1", "Demo", claims=claims_md(not_claims="| Install it with cargo. | an instruction |\n"))

    def test_heading_text_is_a_sentence_and_closing_hashes_are_dropped(self):
        self.assertEqual(self.sentences("# One\n\n###### Six ##\n\n#\n"), ["One", "Six"])

    def test_a_line_starting_with_a_hash_but_not_a_heading_is_prose(self):
        self.assertEqual(self.sentences("#1 fastest memory for agents.\n\n####### seven hashes here\n"),
                         ["#1 fastest memory for agents.", "####### seven hashes here"])
        self.assertFails("#1 fastest memory for agents.", readme=README + "\n#1 fastest memory for agents.\n")


class Fences(Fixture):
    def sentences(self, text):
        return [check_claims.normalise(s) for _, s in check_claims.readme_sentences(text)[0]]

    def test_an_unclosed_fence_fails(self):
        readme = "# Demo\n\nIt stores one thing.\n\n```bash\nIt hides the rest. Install it with cargo.\n"
        self.assertFails("README.md:5: code fence opened here is never closed", readme=readme)
        self.assertEqual(self.cli().returncode, 1)

    def test_a_fence_is_closed_only_by_the_same_character_and_at_least_the_same_length(self):
        text = "````\n```\n~~~~\nstill code.\n````\nAfter code here.\n"
        blocks, problems = check_claims.readme_sentences(text)
        self.assertEqual(([check_claims.normalise(s) for _, s in blocks], problems), (["After code here."], []))
        _, problems = check_claims.readme_sentences("~~~~\ntext\n~~~\nstill hidden.\n")
        self.assertEqual(len(problems), 1)
        _, problems = check_claims.readme_sentences("```\ntext\n``` not a closer\nstill hidden.\n")
        self.assertEqual(len(problems), 1)

    def test_a_closed_fence_with_a_longer_closer_is_fine(self):
        self.assertEqual(check_claims.readme_sentences("```\ncode\n`````\nAfter code here.\n")[1], [])

    def test_backticks_on_one_line_are_not_a_fence(self):
        text = "```inline``` is not a fence.\n"
        self.assertEqual(self.sentences(text), ["inline is not a fence."])
        self.assertEqual(check_claims.readme_sentences(text)[1], [])


class Unbacked(Fixture):
    README_U = README + "\nNobody checks this.\n"
    UNBACKED = "| Nobody checks this. | no test shows it | IP-2b (README wording, owner approves) |\n"

    def test_an_unbacked_sentence_is_accounted_for_warned_and_does_not_fail(self):
        self.write(readme=self.README_U, claims=claims_md(unbacked=self.UNBACKED))
        result = check_claims.check(self.root)
        self.assertEqual(result, ([], ["WARN unbacked: README.md:5: Nobody checks this."], 1, 2, 1, 4))
        done = self.cli()
        self.assertEqual(done.returncode, 0, done.stdout)
        self.assertEqual(done.stdout.splitlines(), [
            "WARN unbacked: README.md:5: Nobody checks this.",
            "ok: 1 claims, 2 not-claims, 1 unbacked, 4 README sentences checked"])

    def test_strict_fails_while_a_sentence_is_unbacked(self):
        self.write(readme=self.README_U, claims=claims_md(unbacked=self.UNBACKED))
        done = self.cli("--strict")
        self.assertEqual(done.returncode, 1)
        self.assertIn("FAIL unbacked (--strict): README.md:5: Nobody checks this.", done.stdout)

    def test_strict_passes_when_nothing_is_unbacked(self):
        self.write()
        self.assertEqual(self.cli("--strict").returncode, 0)

    def test_an_unbacked_row_needs_a_reason_and_a_follow_up(self):
        for row in ("| Nobody checks this. | no test shows it |  |\n", "| Nobody checks this. |  | IP-2b |\n"):
            with self.subTest(row=row):
                self.assertFails("Unbacked row needs a sentence, a reason and a follow-up",
                                 readme=self.README_U, claims=claims_md(unbacked=row))

    def test_a_stale_unbacked_row_fails(self):
        self.assertFails("unbacked row is stale", claims=claims_md(unbacked=self.UNBACKED))

    def test_a_sentence_in_unbacked_and_another_table_fails(self):
        self.assertFails("repeats a sentence", readme=self.README_U,
                         claims=claims_md(not_claims=NOT_CLAIM + "| Nobody checks this. | oops |\n", unbacked=self.UNBACKED))

    def test_a_sentence_in_no_table_still_fails_when_others_are_unbacked(self):
        self.assertFails("README.md:5", "Nobody checks this.", readme=self.README_U, claims=claims_md(unbacked=""))


if __name__ == "__main__":
    unittest.main()
