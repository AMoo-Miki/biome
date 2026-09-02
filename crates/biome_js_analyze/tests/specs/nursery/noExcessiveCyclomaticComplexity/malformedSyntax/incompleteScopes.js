// Incomplete source must not panic. The parse errors appear in the snapshot
// alongside whatever the rule can still score.
function missingBody(a, b

class Unterminated {
	field = a ||

	method(
}

const arrow = (a, b) =>

function missingCondition() {
	if (
}

// A method recovered without a name has neither a name to label nor a keyword
// introducing it, so the diagnostic falls back to the whole member.
class NamelessMethod {
	(a) {
		if (a) {
		}
	}
}

switch (
