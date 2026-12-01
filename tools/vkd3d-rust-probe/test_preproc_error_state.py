import unittest

import preproc_error_state as state


class NativeTraceTests(unittest.TestCase):
    def test_suppression_still_sets_error_and_allows_reuse(self):
        events = [
            ["state", "1", "6", "256", state.SEED.hex(), "5", (state.SEED + b"\0").hex()],
            ["reuse", "1", "35", (state.SEED + state.REUSE + b"\0").hex()],
        ]
        with self.assertRaisesRegex(ValueError, "native state differs"):
            state.verify_direct((1, 0, 256, 0, 0), events, "none")
        events[0][2] = "5"
        state.verify_direct((1, 0, 256, 0, 0), events, "none")
        events[0][1] = "0"
        with self.assertRaisesRegex(ValueError, "native state differs"):
            state.verify_direct((1, 0, 256, 0, 0), events, "none")

    def test_nested_include_close_order(self):
        opening = [
            ["open", "1", "1", "0", b"nested.h".hex()],
            ["open", "1", "0", "1", b"missing%\xff.h".hex()],
        ]
        outcome = ["result", "-4", "0", "0", "1", (state.PUBLIC_DIAGNOSTICS[4] + b"\0").hex()]
        state.verify_public((4, 1), [*opening, ["close"], outcome], "none")
        with self.assertRaisesRegex(ValueError, "callback bytes or order"):
            state.verify_public((4, 1), [["close"], *opening, outcome], "none")

    def test_finite_allocator_cases(self):
        self.assertEqual(state.direct_diagnostic(0, 0, 29, 1), b"E4001: Error directive.")
        self.assertEqual(state.direct_diagnostic(1, 1, 6, 2), b"name%\xff:19:23: E4001: \n")
        self.assertEqual(state.direct_diagnostic(1, 1, 6, 2**32 - 1), b"")


class ProductExtractionTests(unittest.TestCase):
    def test_rejects_variadic_target_or_companion(self):
        variadic = 'unsafe extern "C" fn preproc_error_(args: ...) {}'
        with self.assertRaisesRegex(ValueError, "unique stable Rust function"):
            state.stable_function(variadic, "preproc_error_")
        legacy = "pub(crate) unsafe fn helper(args: ::core::ffi::VaList) {}"
        with self.assertRaisesRegex(ValueError, "unstable cursor"):
            state.stable_function(legacy, "helper")

    def test_retains_emitted_attributes_and_visibility(self):
        slot = "#[repr(C)]\n#[derive(Clone, Copy)]\npub(crate) union Slot { word: u64 }"
        self.assertEqual(state.emitted_type(slot, "union", "Slot"), slot)

    def test_binds_only_the_three_exact_emitted_parser_calls(self):
        branches = []
        for function, error, fmt, _ in state.SITES[:3]:
            branches.append(f'    preproc_error_(ctx, &raw mut yyloc, VKD3D_SHADER_ERROR_PP_{error}, '
                            f'b"{function}\\0", b"{fmt}\\0");')
        opening = 'pub unsafe extern "C" fn preproc_yyparse() {\n'
        parser = opening + "\n".join(branches) + "\n}"
        calls = state.emitted_calls(parser)
        self.assertEqual(len(calls), 3)
        self.assertTrue(all("loc," in call and "yyloc" not in call for call in calls))
        with self.assertRaisesRegex(ValueError, "exactly three"):
            state.emitted_calls(opening + "\n".join(branches[:-1]) + "\n}")
        with self.assertRaisesRegex(ValueError, "exact emitted parser call"):
            state.emitted_calls(parser.replace('b"Error directive.\\0"', 'b"Other\\0"'))


if __name__ == "__main__":
    unittest.main()
