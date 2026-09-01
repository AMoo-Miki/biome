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

This is the metric ESLint's `complexity` rule reports, and it is unrelated to [`noExcessiveCognitiveComplexity`](https://biomejs.dev/linter/rules/no-excessive-cognitive-complexity/), which scores readability rather than path count. `biome migrate eslint --include-nursery` now maps `complexity` to this rule, preserving its severity, maximum, and variant, instead of substituting the cognitive rule.
