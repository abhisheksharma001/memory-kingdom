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
CLAIM = "| C-1 | It stores one thing. | README.md | engine/tests/demo.rs::stores_one_thing | 2026-12-20 |\n"
NOT_CLAIM = "| Install it with cargo. | an instruction |\n"


def claims_md(claims=CLAIM, not_claims=NOT_CLAIM):
    return f"# Claims\n\n## Claims\n\n{HEADER}{claims}\n## Not claims\n\n{NOT_HEADER}{not_claims}"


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
        return check_claims.check(self.root)[0]

    def assertFails(self, *needles, **kwargs):
        errors = self.errors(**kwargs)
        self.assertTrue(errors, "the check passed but should have failed")
        text = "\n".join(errors)
        for needle in needles:
            self.assertIn(needle, text)

    def cli(self):
        return subprocess.run(
            [sys.executable, "-B", str(HERE / "check_claims.py"), "--root", str(self.root)],
            capture_output=True, text=True)


class Controls(Fixture):
    def test_a_clean_fixture_passes(self):
        self.write()
        self.assertEqual(check_claims.check(self.root), ([], 1, 1, 2))
        done = self.cli()
        self.assertEqual(done.returncode, 0, done.stdout)
        self.assertEqual(done.stdout.strip(), "ok: 1 claims, 1 not-claims, 2 README sentences checked")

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
        self.assertFails("no sentences found", readme="# Only a heading\n")


class Rows(Fixture):
    def test_a_row_with_no_test_fails(self):
        self.assertFails("C-1 names no test", claims=claims_md(CLAIM.replace("engine/tests/demo.rs::stores_one_thing", "")))

    def test_a_helper_that_is_not_a_test_fails(self):
        self.assertFails("not a #[test]", rust="fn stores_one_thing() {}\n")

    def test_an_ignored_test_fails(self):
        self.assertFails("#[ignore]d", rust="#[test]\n#[ignore]\nfn stores_one_thing() {}\n")

    def test_a_test_with_other_attributes_and_comments_passes(self):
        self.assertEqual(self.errors(rust="#[test]\n// note\n#[should_panic]\nfn stores_one_thing() {}\n"), [])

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


class Reading(Fixture):
    def sentences(self, text):
        return [check_claims.normalise(s) for _, s in check_claims.readme_sentences(text)]

    def test_code_headings_tables_badges_and_rules_are_skipped(self):
        text = ("# Title\n\n[![ci](a.svg)](b)\n\n```bash\ncargo build.\n```\n\n| a | b |\n|---|---|\n\n---\n\nOne real sentence.\n")
        self.assertEqual(self.sentences(text), ["One real sentence."])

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
        self.assertEqual(check_claims.check(self.root)[0], [])


if __name__ == "__main__":
    unittest.main()
