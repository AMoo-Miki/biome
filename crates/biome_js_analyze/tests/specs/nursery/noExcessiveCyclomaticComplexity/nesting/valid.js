/* should not generate diagnostics */

// Both shapes score six, so a maximum of six allows both. A metric that
// penalized depth would report the nested one.
function sequential(a, b, c, d, e) {
	if (a) {
		return 1;
	}
	if (b) {
		return 2;
	}
	if (c) {
		return 3;
	}
	if (d) {
		return 4;
	}
	if (e) {
		return 5;
	}
	return 6;
}

function nested(a, b, c, d, e) {
	if (a) {
		if (b) {
			if (c) {
				if (d) {
					if (e) {
						return 5;
					}
				}
			}
		}
	}
	return 6;
}
