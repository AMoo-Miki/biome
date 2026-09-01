// The `invalidOptions` fixtures share this source so that the snapshot can tell
// the possible outcomes apart instead of only showing a deserialization error.
//
// Having reported a rejected option, the spec harness goes on to analyze the
// source with default options; the CLI instead refuses to lint the file. That
// harness fallback is what distinguishes the outcomes here. Exactly one lint
// diagnostic, on `manyPaths`, means the option object was rejected whole and the
// default maximum of 20 applied; two mean deserialization kept a good key
// alongside a rejected one; none means the rule was disabled. A source whose
// only scope scored 2 produces none of those, which is why it could not tell
// them apart.

function twoPaths(a) {
	return a || 1;
}

// Twenty-four logical operators, so a complexity of 25, which exceeds the
// default maximum and would therefore reveal a silent fallback to it.
function manyPaths(v) {
	return v[0] || v[1] || v[2] || v[3] || v[4] || v[5] || v[6] || v[7] ||
		v[8] || v[9] || v[10] || v[11] || v[12] || v[13] || v[14] || v[15] ||
		v[16] || v[17] || v[18] || v[19] || v[20] || v[21] || v[22] || v[23] ||
		v[24];
}
