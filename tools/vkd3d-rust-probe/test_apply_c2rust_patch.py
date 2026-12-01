from pathlib import Path
import tempfile
import hashlib
import json
import subprocess
import unittest
from unittest.mock import patch

import apply_c2rust_patch
import full_compiler


class ApplyPatchTests(unittest.TestCase):
    def test_wrong_revision_aborts_before_any_mutation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with patch.object(apply_c2rust_patch.subprocess, 'check_output', return_value='wrong\n') as git:
                with self.assertRaisesRegex(ValueError, 'revision differs'):
                    apply_c2rust_patch.apply(root, root / 'artifacts')
                self.assertEqual(git.call_count, 1)

    def test_dirty_pinned_source_aborts_before_patch(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with patch.object(apply_c2rust_patch.subprocess, 'check_output',
                              side_effect=[apply_c2rust_patch.REVISION + '\n', ' M source.rs\n']) as git:
                with self.assertRaisesRegex(ValueError, 'must be clean'):
                    apply_c2rust_patch.apply(root, root / 'artifacts')
                self.assertEqual(git.call_count, 2)


class RequiredRelationsSourceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.patch = (Path(__file__).parent / 'patches/c2rust-win64-abi.patch').read_text()
        cls.sections = cls.patch.split('diff --git ')[1:]
        section = next(s for s in cls.sections if s.startswith(
            'a/c2rust-transpile/src/c_ast/closed_variadic.rs '))
        cls.source = '\n'.join(line[1:] for line in section.splitlines()
                               if line.startswith('+') and not line.startswith('+++')) + '\n'

    def test_common_plan_patch_scope_preserves_inventory_contract(self):
        self.assertEqual(len(apply_c2rust_patch.patch_destinations(
            Path(__file__).parent / 'patches/c2rust-win64-abi.patch')), len(self.sections))
        others = ''.join('diff --git ' + s for s in self.sections if not s.startswith(
            'a/c2rust-transpile/src/c_ast/closed_variadic.rs '))
        self.assertEqual(hashlib.sha256(others.encode()).hexdigest(), '0a2f6e06f185dc0eaea337061bda85e4bf058847a58ddd9b78e5339cfa45aa82')
        inventory = self.source.split('    pub fn closed_variadic_inventory(', 1)[1].split('#[cfg(test)]', 1)[0]
        self.assertEqual(hashlib.sha256(inventory.encode()).hexdigest(), 'fe98bb97bd17641f186a1c4244571e04474eab1bdfa52182fcfecce141a733cb')

    def test_required_facts_remain_witness_only_and_reached_by_named_unit(self):
        witness = self.source.split('    pub fn cursor_witness(', 1)[1].split(
            '    pub fn closed_variadic_inventory(', 1)[0]
        self.assertIn('"required_relations": self.cursor_required_relations(unit, &owners)', witness)
        relations = self.source.split('    fn cursor_required_relations(', 1)[1].split(
            '    /// A separate raw witness.', 1)[0]
        for table in ('roots', 'types', 'cursors', 'native_records', 'enum_owners',
                      'builtin_declarations', 'builtin_endpoints'):
            self.assertIn('"' + table + '"', relations)
        self.assertIn('"schema": 1, "authorization": "witness_only"', relations)
        unit = self.source.split(
            '    fn closed_variadic_inventory_uses_promoted_ast_types_and_linker_identity() {', 1)[1]
        self.assertTrue(unit.startswith('\n        cursor_required_relations_are_bounded_native_facts();\n'))
        helper = self.source.split('    fn cursor_required_relations_are_bounded_native_facts() {', 1)[1].split('    #[test]', 1)[0]
        for control in ('source_array_elements.remove', 'source_typedef_types.remove',
                        'native_va_list_records.remove', 'variants.push',
                        'BuiltinFnToFnPtr', '"unknown".into()', 'CTypeId(998)',
                        '"restrict"', '"ASTContext.getVaListTagDecl"'):
            self.assertIn(control, helper)
        self.assertNotIn('#[cfg', helper)
        self.assertNotIn('return;', helper)


    def test_retarget_fixture_has_imported_linker_identity(self):
        helper = self.source.split('    fn cursor_required_relations_are_bounded_native_facts() {', 1)[1]
        fixture = 'ast.linker_names.insert(CDeclId(60), "body".into());'
        self.assertIn(fixture, helper)
        self.assertLess(helper.index(fixture), helper.index('*decl = CDeclId(60);'))

    def test_body_collection_prunes_types_and_nonlexical_declarations(self):
        walk = self.source.split('    fn cursor_required_relations(', 1)[1].split('        let mut builtin_ids', 1)[0]
        self.assertNotIn('DFExpr', walk)
        self.assertIn('node.type_().is_some()', walk)
        self.assertIn('Some(CDeclKind::Variable { .. })) { continue; }', walk)
        self.assertIn('filter(|child| child.type_().is_none())', walk)
        helper = self.source.split('    fn cursor_required_relations_are_bounded_native_facts() {', 1)[1]
        for control in ('CTypeKind::Struct(CDeclId(90))', 'CDeclId(91)',
                        'Some(CExprId(810))', 'Some(CExprId(80))',
                        'positive["enum_owners"].as_array().unwrap().len(), 1'):
            self.assertIn(control, helper)

    def test_depth_checks_are_per_root_and_named_unit_covers_renaming(self):
        relation = self.source.split('    fn required_type_relation(', 1)[1].split('    fn required_native_record(', 1)[0]
        self.assertIn('depth > 32 || visiting.contains(&id)', relation)
        self.assertIn('checked.get(&(id, depth))', relation)
        self.assertNotIn('rows.insert', relation)
        roots = self.source.split('        let mut root_facts = vec![];', 1)[1].split('        let mut native_ids', 1)[0]
        self.assertIn('&mut HashSet::new(), &mut HashMap::new(), 0', roots)
        self.assertIn('fact["unproved"]', roots)
        self.assertIn('root_proved.get(&CTypeId(id)) == Some(&true)', self.source)
        unit = self.source.split('    fn closed_variadic_inventory_uses_promoted_ast_types_and_linker_identity() {', 1)[1]
        self.assertIn('cursor_required_relations_depth_is_per_root();', unit)
        helper = self.source.split('    fn cursor_required_relations_depth_is_per_root() {', 1)[1].split('    fn cursor_required_relations_are_bounded_native_facts()', 1)[0]
        for control in ('[0u64, 20, 255]', '[false, true]', 'normalize(&mut facts, mask)',
                        'assert_eq!(&facts, expected)', 'vec![q(1)]', 'CTypeKind::Paren(t(20))'):
            self.assertIn(control, helper)


class AppliedSourceEvidenceTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.source = self.root / 'source'
        self.source.mkdir()
        self.artifacts = self.root / 'evidence'
        self.tool = self.root / 'tool'
        (self.tool / 'bin').mkdir(parents=True)
        for name in ('c2rust', 'c2rust-transpile'):
            (self.tool / 'bin' / name).write_bytes(name.encode())
        subprocess.run(['git', 'init', '-q', str(self.source)], check=True)
        (self.source / 'existing.rs').write_text('old\n')
        subprocess.run(['git', '-C', str(self.source), 'add', '.'], check=True)
        subprocess.run(['git', '-C', str(self.source), '-c', 'user.name=Test',
                        '-c', 'user.email=test@example.invalid', '-c', 'core.hooksPath=/dev/null',
                        'commit', '-qm', 'fixture'], check=True)
        revision = subprocess.check_output(['git', '-C', str(self.source), 'rev-parse', 'HEAD'], text=True).strip()
        helper = self.root / 'helper.py'
        patches = self.root / 'patches'
        patches.mkdir()
        self.patch = patches / 'c2rust-win64-abi.patch'
        self.patch.write_text('diff --git a/existing.rs b/existing.rs\n--- a/existing.rs\n+++ b/existing.rs\n'
                              '@@ -1 +1 @@\n-old\n+new\n'
                              'diff --git a/closed_variadic.rs b/closed_variadic.rs\nnew file mode 100644\n'
                              '--- /dev/null\n+++ b/closed_variadic.rs\n@@ -0,0 +1 @@\n+new module\n')
        for name, value in [('REVISION', revision), ('__file__', str(helper))]:
            mocking = patch.object(apply_c2rust_patch, name, value)
            mocking.start()
            self.addCleanup(mocking.stop)

    def test_new_source_is_saved_hashed_and_reconstructible(self):
        record = apply_c2rust_patch.apply(self.source, self.artifacts)
        self.assertEqual(set(record['modified_source_sha256']), {'existing.rs', 'closed_variadic.rs'})
        retained = self.artifacts / 'c2rust-applied-source/closed_variadic.rs'
        self.assertEqual(retained.read_bytes(), b'new module\n')
        reconstructed = self.root / 'reconstructed'
        subprocess.run(['git', 'clone', '-q', str(self.source), str(reconstructed)], check=True)
        subprocess.run(['git', '-C', str(reconstructed), 'apply',
                        str(self.artifacts / 'c2rust-source.patch')], check=True)
        for name, expected in record['modified_source_sha256'].items():
            self.assertEqual(apply_c2rust_patch.digest(reconstructed / name), expected)

    def test_incomplete_new_source_evidence_fails(self):
        apply_c2rust_patch.apply(self.source, self.artifacts)
        (self.artifacts / 'c2rust-applied-source/closed_variadic.rs').unlink()
        with self.assertRaisesRegex(ValueError, 'missing patch destination'):
            apply_c2rust_patch.bind_tool(self.source, self.artifacts, self.tool)
        self.assertFalse((self.tool / 'source-receipt.json').exists())

    def test_product_patch_binds_final_source_and_requires_retained_delta(self):
        product = self.patch.with_name(apply_c2rust_patch.PRODUCT_PATCH)
        product.write_text('diff --git a/existing.rs b/existing.rs\n--- a/existing.rs\n+++ b/existing.rs\n'
                           '@@ -1 +1 @@\n-new\n+product\n')
        record = apply_c2rust_patch.apply(self.source, self.artifacts, member_name_product=True)
        self.assertEqual((self.source / 'existing.rs').read_bytes(), b'product\n')
        self.assertEqual(record['member_name_patch_sha256'], apply_c2rust_patch.digest(product))
        apply_c2rust_patch.bind_tool(self.source, self.artifacts, self.tool)
        apply_c2rust_patch.verify_tool(self.tool)
        (self.tool / 'source-evidence' / product.name).write_text('changed')
        with self.assertRaisesRegex(ValueError, 'MemberName product patch evidence differs'):
            apply_c2rust_patch.verify_tool(self.tool)

    def test_block_name_stack_binds_both_patches_and_final_destinations(self):
        member = self.patch.with_name(apply_c2rust_patch.PRODUCT_PATCH)
        member.write_text('diff --git a/existing.rs b/existing.rs\n--- a/existing.rs\n+++ b/existing.rs\n'
                          '@@ -1 +1 @@\n-new\n+member\n')
        block = self.patch.with_name(apply_c2rust_patch.BLOCK_NAME_PATCH)
        block.write_text('diff --git a/existing.rs b/existing.rs\n--- a/existing.rs\n+++ b/existing.rs\n'
                         '@@ -1 +1 @@\n-member\n+block\n'
                         'diff --git a/block_name.rs b/block_name.rs\nnew file mode 100644\n'
                         '--- /dev/null\n+++ b/block_name.rs\n@@ -0,0 +1 @@\n+block module\n')
        record = apply_c2rust_patch.apply(self.source, self.artifacts, block_name_product=True)
        self.assertEqual(record['member_name_patch_sha256'], apply_c2rust_patch.digest(member))
        self.assertEqual(record['block_name_patch_sha256'], apply_c2rust_patch.digest(block))
        self.assertEqual((self.source / 'existing.rs').read_bytes(), b'block\n')
        self.assertEqual(set(record['modified_source_sha256']),
                         {'existing.rs', 'closed_variadic.rs', 'block_name.rs'})
        apply_c2rust_patch.bind_tool(self.source, self.artifacts, self.tool)
        retained = self.artifacts / 'early-tool-identity'
        tool = retained / 'bin/c2rust-transpile'
        with patch.object(full_compiler, '__file__', str(self.root / 'helper.py')):
            full_compiler.verify_cursor_tool(tool, member_name_product=True, block_name_product=True)
            original = block.read_bytes()
            block.write_bytes(original + b'\n')
            with self.assertRaisesRegex(ValueError, 'differs from reviewed BlockName product patch'):
                full_compiler.verify_cursor_tool(tool)
            block.write_bytes(original)
        (retained / 'source-evidence/c2rust-applied-source/block_name.rs').unlink()
        with self.assertRaisesRegex(ValueError, 'missing patch destination block_name.rs'):
            apply_c2rust_patch.verify_tool(retained)
        retained_block = self.tool / 'source-evidence' / block.name
        retained_block.write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError, 'BlockName product patch evidence differs'):
            apply_c2rust_patch.verify_tool(self.tool)

    def test_preproc_error_requires_and_binds_the_complete_patch_stack(self):
        reviewed = self.patch.with_name(apply_c2rust_patch.PREPROC_ERROR_PATCH)
        with patch.object(full_compiler, '__file__', str(self.root / 'helper.py')):
            for filename, before, after in (
                    (apply_c2rust_patch.PRODUCT_PATCH, 'new', 'member'),
                    (apply_c2rust_patch.BLOCK_NAME_PATCH, 'member', 'block'),
                    (reviewed.name, 'block', 'preproc')):
                self.patch.with_name(filename).write_text(
                    'diff --git a/existing.rs b/existing.rs\n--- a/existing.rs\n+++ b/existing.rs\n'
                    f'@@ -1 +1 @@\n-{before}\n+{after}\n')
            record = apply_c2rust_patch.apply(self.source, self.artifacts, preproc_error_product=True)
            self.assertEqual((self.source / 'existing.rs').read_bytes(), b'preproc\n')
            self.assertEqual(record['preproc_error_patch_sha256'], apply_c2rust_patch.digest(reviewed))
            apply_c2rust_patch.bind_tool(self.source, self.artifacts, self.tool)
            retained = self.artifacts / 'early-tool-identity'
            tool = retained / 'bin/c2rust-transpile'
            full_compiler.verify_cursor_tool(tool, preproc_error_product=True)
            full_compiler.verify_cursor_tool(tool, block_name_product=True)
            reviewed.write_bytes(reviewed.read_bytes() + b'\n')
            with self.assertRaisesRegex(ValueError, 'differs from reviewed PreprocError product patch'):
                full_compiler.verify_cursor_tool(tool)
            evidence = retained / 'source-evidence/c2rust-patch.json'
            del record['block_name_patch_sha256']
            evidence.write_text(json.dumps(record))
            (evidence.parent / apply_c2rust_patch.BLOCK_NAME_PATCH).unlink()
            with self.assertRaisesRegex(ValueError, 'PreprocError patch evidence requires the BlockName patch'):
                apply_c2rust_patch.verify_tool(retained)

    def test_stable_variadics_binds_its_delta_and_all_three_prior_patches(self):
        before = 'new'
        for filename, key, _ in apply_c2rust_patch.PRODUCT_PATCHES:
            self.patch.with_name(filename).write_text(
                'diff --git a/existing.rs b/existing.rs\n--- a/existing.rs\n+++ b/existing.rs\n'
                f'@@ -1 +1 @@\n-{before}\n+{key}\n')
            before = key
        record = apply_c2rust_patch.apply(self.source, self.artifacts, stable_variadics_product=True)
        for filename, key, _ in apply_c2rust_patch.PRODUCT_PATCHES:
            self.assertEqual(record[key], apply_c2rust_patch.digest(self.patch.with_name(filename)))
        self.assertEqual((self.source / 'existing.rs').read_text(), before + '\n')
        apply_c2rust_patch.bind_tool(self.source, self.artifacts, self.tool)
        tool = self.tool / 'bin/c2rust-transpile'
        with patch.object(full_compiler, '__file__', str(self.root / 'helper.py')):
            full_compiler.verify_cursor_tool(tool, stable_variadics_product=True)
            stable_patch = self.patch.with_name(apply_c2rust_patch.STABLE_VARIADICS_PATCH)
            stable_patch.write_bytes(stable_patch.read_bytes() + b'\n')
            with self.assertRaisesRegex(ValueError, 'differs from reviewed StableVariadics product patch'):
                full_compiler.verify_cursor_tool(tool)
        retained = self.tool / 'source-evidence'
        del record['preproc_error_patch_sha256']
        (retained / 'c2rust-patch.json').write_text(json.dumps(record))
        (retained / apply_c2rust_patch.PREPROC_ERROR_PATCH).unlink()
        with self.assertRaisesRegex(ValueError, 'StableVariadics patch evidence requires the PreprocError patch'):
            apply_c2rust_patch.verify_tool(self.tool)

    def test_base_tool_cannot_enable_block_name(self):
        apply_c2rust_patch.apply(self.source, self.artifacts)
        apply_c2rust_patch.bind_tool(self.source, self.artifacts, self.tool)
        with patch.object(full_compiler, '__file__', str(self.root / 'helper.py')):
            with self.assertRaisesRegex(ValueError, 'differs from reviewed MemberName product patch'):
                full_compiler.verify_cursor_tool(self.tool / 'bin/c2rust-transpile', block_name_product=True)
            with self.assertRaisesRegex(ValueError, 'differs from reviewed MemberName product patch'):
                full_compiler.verify_cursor_tool(self.tool / 'bin/c2rust-transpile', preproc_error_product=True)
        (self.tool / 'source-evidence' / apply_c2rust_patch.BLOCK_NAME_PATCH).write_bytes(b'unbound')
        with self.assertRaisesRegex(ValueError, 'unbound BlockName product patch evidence'):
            apply_c2rust_patch.verify_tool(self.tool)

    def test_tool_receipt_binds_new_module_and_binaries(self):
        apply_c2rust_patch.apply(self.source, self.artifacts)
        apply_c2rust_patch.bind_tool(self.source, self.artifacts, self.tool)
        apply_c2rust_patch.verify_tool(self.tool)
        binary = self.tool / 'bin/c2rust-transpile'
        original_binary = binary.read_bytes()
        binary.write_bytes(b'changed binary')
        with self.assertRaisesRegex(ValueError, 'tool binary'):
            apply_c2rust_patch.verify_tool(self.tool)
        binary.write_bytes(original_binary)
        (self.tool / 'source-evidence/c2rust-applied-source/closed_variadic.rs').write_text('changed')
        with self.assertRaisesRegex(ValueError, 'hash differs'):
            apply_c2rust_patch.verify_tool(self.tool)

    def test_incomplete_hash_manifest_fails(self):
        apply_c2rust_patch.apply(self.source, self.artifacts)
        receipt = self.artifacts / 'c2rust-patch.json'
        record = json.loads(receipt.read_text())
        del record['modified_source_sha256']['closed_variadic.rs']
        receipt.write_text(json.dumps(record))
        with self.assertRaisesRegex(ValueError, 'incomplete'):
            apply_c2rust_patch.verify_evidence(self.artifacts)

    def test_unsafe_duplicate_missing_and_symlink_destinations_fail(self):
        original = self.patch.read_text()
        for text in [original + original, original.replace('closed_variadic.rs', '../outside.rs'),
                     original.replace('closed_variadic.rs', './module.rs'),
                     original.replace('closed_variadic.rs', 'dir//module.rs'),
                     original.replace('closed_variadic.rs', '/absolute.rs'),
                     original.replace('closed_variadic.rs', 'C:/module.rs'),
                     original.replace('+++ b/closed_variadic.rs', '+++ /dev/null'),
                     original.replace('new file mode 100644', 'new file mode 120000')]:
            with self.subTest(text=text):
                self.patch.write_text(text)
                with self.assertRaises(ValueError):
                    apply_c2rust_patch.apply(self.source, self.artifacts)
                self.assertEqual((self.source / 'existing.rs').read_text(), 'old\n')
        self.patch.write_text(original)
        (self.source / 'closed_variadic.rs').symlink_to(self.root / 'outside.rs')
        with self.assertRaisesRegex(ValueError, 'symlink patch destination'):
            apply_c2rust_patch.source_file(self.source, 'closed_variadic.rs', required=False)


class ToolIdentityRetentionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.source = self.root / 'source'
        self.artifacts = self.root / 'logs'
        self.tool = self.root / 'tool'
        self.source.mkdir()
        self.artifacts.mkdir()
        (self.tool / 'bin').mkdir(parents=True)
        for name in ('c2rust', 'c2rust-transpile'):
            (self.tool / 'bin' / name).write_bytes(name.encode())
        (self.tool / 'unrelated-cache').write_bytes(b'must not retain')
        (self.source / 'module.rs').write_bytes(b'mapped source\n')
        saved_patch = self.artifacts / 'c2rust-source.patch'
        saved_patch.write_text('diff --git a/module.rs b/module.rs\nnew file mode 100644\n'
                               '--- /dev/null\n+++ b/module.rs\n@@ -0,0 +1 @@\n+mapped source\n')
        saved_source = self.artifacts / 'c2rust-applied-source'
        saved_source.mkdir()
        (saved_source / 'module.rs').write_bytes((self.source / 'module.rs').read_bytes())
        record = {'original_revision': apply_c2rust_patch.REVISION,
                  'patch_sha256': apply_c2rust_patch.digest(saved_patch),
                  'applied_diff_sha256': apply_c2rust_patch.digest(saved_patch),
                  'modified_source_sha256': {'module.rs': apply_c2rust_patch.digest(self.source / 'module.rs')}}
        (self.artifacts / 'c2rust-patch.json').write_text(json.dumps(record))

    def test_bind_retains_only_verified_identity_before_returning(self):
        apply_c2rust_patch.bind_tool(self.source, self.artifacts, self.tool)
        retained = self.artifacts / 'early-tool-identity'
        apply_c2rust_patch.verify_tool(retained)
        files = json.loads((retained / 'retention.json').read_text())['files']
        self.assertEqual(set(files), {'bin/c2rust', 'bin/c2rust-transpile', 'source-receipt.json',
                                     'source-evidence/c2rust-patch.json', 'source-evidence/c2rust-source.patch',
                                     'source-evidence/c2rust-applied-source/module.rs'})
        self.assertEqual({str(p.relative_to(retained)) for p in retained.rglob('*') if p.is_file()},
                         set(files) | {'retention.json'})
        for name, identity in files.items():
            with self.subTest(name=name):
                original = self.tool / name
                self.assertEqual((retained / name).read_bytes(), original.read_bytes())
                self.assertEqual(identity, {'source': str(original.resolve()),
                                           'sha256': apply_c2rust_patch.digest(original),
                                           'bytes': original.stat().st_size})

    def test_corrupt_copy_fails_before_retention_manifest(self):
        copy = apply_c2rust_patch.shutil.copy2
        def corrupt(source, destination):
            result = copy(source, destination)
            if Path(destination).as_posix().endswith('early-tool-identity/bin/c2rust-transpile'):
                Path(destination).write_bytes(b'corrupt')
            return result
        with patch.object(apply_c2rust_patch.shutil, 'copy2', side_effect=corrupt):
            with self.assertRaisesRegex(ValueError, 'retained tool identity differs'):
                apply_c2rust_patch.bind_tool(self.source, self.artifacts, self.tool)
        self.assertFalse((self.artifacts / 'early-tool-identity/retention.json').exists())

    def test_symlink_binary_is_rejected(self):
        binary = self.tool / 'bin/c2rust-transpile'
        binary.unlink()
        binary.symlink_to(self.source / 'module.rs')
        with self.assertRaisesRegex(ValueError, 'symlink patch destination'):
            apply_c2rust_patch.bind_tool(self.source, self.artifacts, self.tool)
        self.assertFalse((self.artifacts / 'early-tool-identity').exists())


if __name__ == '__main__':
    unittest.main()
