// An enum member is initialized unconditionally, so its initializer is not a
// default and opens no scope of its own. Only the operators written inside it
// count, and they belong to the enclosing function.
//
// Against a maximum of zero each function reports its exact complexity, so a
// number one higher than the comment says would mean an initializer was scored.

// One for the scope, one for the `||`.
export function computedMembers(flag: number) {
	enum Size {
		Small = 1,
		Large = flag || 2,
	}
	return Size;
}

// One for the scope. Members without an initializer add nothing either.
export function implicitMembers() {
	enum Direction {
		Up,
		Down,
	}
	return Direction;
}

// One for the scope, one for the conditional. A `const` enum is scored the same
// way, and a branch written inside a member still belongs to this function.
export function constMembers(flag: number) {
	const enum Flag {
		Off = 0,
		On = flag ? 1 : 2,
	}
	return Flag;
}
