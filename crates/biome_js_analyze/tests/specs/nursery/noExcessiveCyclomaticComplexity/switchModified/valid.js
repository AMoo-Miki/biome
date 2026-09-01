/* should not generate diagnostics */

// A `switch` with three cases scores two under `modified`, so a maximum of two
// allows it. Under `classic` the same source would score four.
function pick(value) {
	switch (value) {
		case 1:
			return "one";
		case 2:
			return "two";
		case 3:
			return "three";
		default:
			return "other";
	}
}
