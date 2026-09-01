/* should not generate diagnostics */

// Extracting a branch into a helper lowers the score of the original scope, so
// against a maximum of two both scopes are allowed. If nested bodies leaked into
// their parent, `size` would score four and be reported.
function size(value) {
	return value > 5 ? describeLarge(value) : "small";
}

function describeLarge(value) {
	return value > 10 ? "large" : "medium";
}
