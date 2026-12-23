"""Judge values by JSON Schema for tests/schema.rs.

Reads [[schema, [value, ...]], ...] and writes [[bool, ...], ...]. Exits with an error if a
schema is not valid Draft 2020-12.
"""
import json
import sys

from jsonschema import Draft202012Validator

verdicts = []
for schema, values in json.load(sys.stdin):
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema)
    verdicts.append([validator.is_valid(value) for value in values])
json.dump(verdicts, sys.stdout)
