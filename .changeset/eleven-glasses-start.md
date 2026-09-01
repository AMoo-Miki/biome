---
"@biomejs/biome": patch
---

Added the nursery rule [`noExcessiveCyclomaticComplexity`](https://biomejs.dev/linter/rules/no-excessive-cyclomatic-complexity/), which reports functions, methods, class field initializers, and class static blocks whose cyclomatic complexity exceeds `maxAllowedComplexity` (default `20`). It counts the linearly independent paths through a scope, so the following is reported with a maximum of `2`:

```js
function size(value) {
	if (value > 10) {
		return "large";
	} else if (value > 5) {
		return "medium";
	}
	return "small";
}
```

The `variant` option selects how a `switch` is scored: `"classic"` (the default) charges one per `case` clause, while `"modified"` charges one for the whole statement.

This rule reports a McCabe-style cyclomatic complexity count that matches ESLint's [`complexity`](https://eslint.org/docs/latest/rules/complexity) rule. It is unrelated to [`noExcessiveCognitiveComplexity`](https://biomejs.dev/linter/rules/no-excessive-cognitive-complexity/), which scores readability rather than path count. Where ESLint's own handling departs from the metric, this rule follows the metric: the initializer of an `accessor` field is scored as its own scope rather than charged to the surrounding code.

`biome migrate eslint --include-nursery` now maps `complexity` to this rule, preserving its severity, maximum, and variant, instead of substituting the cognitive rule. As a result, `noExcessiveCognitiveComplexity` no longer lists ESLint's `complexity` as a source. The deprecated `{ "maximum": 0 }` form migrates literally and reports every scope, whereas ESLint resolves it to `undefined` and reports nothing. A bare `0` and `{ "max": 0 }` report every scope in both tools.
