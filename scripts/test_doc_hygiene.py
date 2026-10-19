#!/usr/bin/env python3
"""R1 structural regressions; run with python3 -B scripts/test_doc_hygiene.py."""

import unittest

from doc_hygiene_r1 import findings


def entry(body="", declaration="none", status="RESOLVED", issue_id="OI-9999-001"):
    field = "" if declaration is None else f"- **Outstanding:** {declaration}\n"
    return (
        f"## {issue_id}: Example\n\n- **Status:** {status}\n{field}\n"
        f"### Verification\n\n- [x] Implemented and verified.\n{body}\n"
    )


class R1Tests(unittest.TestCase):
    def assert_stranded(self, text):
        actual = findings(text)
        self.assertEqual(len(actual), 1, actual)
        self.assertIn("OI-9999-001: fully discharged", actual[0])

    def test_historical_html_comment_does_not_suppress_archival(self):
        self.assert_stranded(entry("<!-- Was pending; now verified.\n- [ ] Old box. -->"))

    def test_negated_pending_work_does_not_suppress_archival(self):
        self.assert_stranded(entry("This is not a pending follow-up."))

    def test_other_entry_state_does_not_suppress_archival(self):
        self.assert_stranded(entry("OI-9999-002 remains open for a different reason."))

    def test_real_obligation_without_declaration_requires_review_not_archival(self):
        text = entry("The manual synchronization is owed by this issue.", declaration=None)
        actual = findings(text)
        self.assertEqual(len(actual), 1, actual)
        self.assertIn("needs a header", actual[0])
        self.assertNotIn("fully discharged", actual[0])
        # No word from the old keyword list is needed to retain this work.
        self.assertEqual(findings(entry(declaration="work: synchronize the manual")), [])

    def test_unchecked_work_needs_no_extra_declaration(self):
        self.assertEqual(
            findings(entry("- [ ] Synchronize the manual.", declaration=None)), []
        )

    def test_none_conflicts_with_an_unchecked_box(self):
        actual = findings(entry("- [ ] Synchronize the manual."))
        self.assertEqual(len(actual), 1)
        self.assertIn("conflicts with an unchecked box", actual[0])

    def test_fenced_examples_do_not_supply_open_work_or_issue_boundaries(self):
        for fence in ["```", "~~~~"]:
            with self.subTest(fence=fence):
                example = f"{fence}md\n- [ ] Example\n## OI-9999-002: Fake\n{fence}"
                self.assert_stranded(entry(example))

    def test_update_cannot_supply_a_current_header_declaration(self):
        actual = findings(entry(
            "### Update\n- **Outstanding:** work: historical text", declaration=None
        ))
        self.assertEqual(len(actual), 1)
        self.assertIn("needs a header", actual[0])

    def test_literal_comment_marker_in_code_does_not_hide_later_entries(self):
        first = entry("```md\n<!--\n```", status="OPEN", declaration=None)
        self.assert_stranded(first + entry())

    def test_unterminated_markup_fails_instead_of_hiding_work(self):
        for suffix in ["<!--", "```md"]:
            with self.subTest(suffix=suffix):
                actual = findings(entry() + suffix)
                self.assertEqual(len(actual), 1)
                self.assertIn("completion scan is incomplete", actual[0])

    def test_duplicate_or_empty_declarations_are_rejected(self):
        for value in ["", "work:", "later", "none\n- **Outstanding:** work: synchronize"]:
            with self.subTest(value=value):
                actual = findings(entry(declaration=value))
                self.assertEqual(len(actual), 1, actual)
                self.assertNotIn("fully discharged", actual[0])

    def test_neighbor_and_archive_index_cannot_supply_work(self):
        neighbor = entry(
            "- [ ] Another issue's work.", declaration=None, issue_id="OI-9999-002"
        )
        self.assert_stranded(entry() + neighbor)
        self.assert_stranded(entry() + "## Archived entries\n- [ ] Index example\npending\n")

    def test_only_terminal_statuses_require_a_completion_declaration(self):
        for status in ["RESOLVED", "CLOSED", "WONTFIX", "DUPLICATE"]:
            with self.subTest(status=status):
                self.assert_stranded(entry(status=status))
        self.assertEqual(findings(entry(status="OPEN", declaration=None)), [])


if __name__ == "__main__":
    unittest.main()
