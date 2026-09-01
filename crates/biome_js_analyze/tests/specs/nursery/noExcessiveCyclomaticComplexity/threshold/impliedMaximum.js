// This fixture deliberately configures no options, so the default maximum is
// what it tests. The two scopes below straddle 20: if the default drifts, they
// stop straddling it and this snapshot changes.
//
// The value is a contract rather than a preference. ESLint's own default is 20,
// and the migration relies on the two defaults being equal to justify dropping
// the option from a configuration that only sets a severity.

// Nineteen logical operators, so a complexity of exactly 20, which is allowed
// because a scope is reported only when it exceeds the maximum.
function atTheMaximum(v) {
	return v[0] || v[1] || v[2] || v[3] || v[4] || v[5] || v[6] || v[7] ||
		v[8] || v[9] || v[10] || v[11] || v[12] || v[13] || v[14] || v[15] ||
		v[16] || v[17] || v[18] || v[19];
}

// Twenty logical operators, so a complexity of 21, which is reported.
function aboveTheMaximum(v) {
	return v[0] || v[1] || v[2] || v[3] || v[4] || v[5] || v[6] || v[7] ||
		v[8] || v[9] || v[10] || v[11] || v[12] || v[13] || v[14] || v[15] ||
		v[16] || v[17] || v[18] || v[19] || v[20];
}
