// TypeScript members that declare a signature without a body still open a
// scope, because a signature is a callable whose complexity is scored on its
// own. Each one below therefore reports a complexity of 1 against a maximum of
// zero, and removing any of its kinds from the rule's scope predicates makes a
// diagnostic disappear from this snapshot.
//
// The maximum is zero on purpose. At any higher maximum a signature scores 1,
// reports nothing, and the fixture would pass even if the kind were dropped.

declare function declared(a: string): void;

// Biome's parser accepts a parameter default on a body-less signature even
// though TypeScript rejects it. The default is scored like any other, so this
// is the one signature here that does not score 1, and the snapshot records the
// higher score rather than implying every signature is branch-free.
declare function defaulted(a = 1, b = 2): void;

declare module "ambient" {
	export default function exported(a: string): void;
}

// An initializer in an ambient class is a field-initializer scope, so the
// logical operator is scored here and not against the surrounding module.
declare class Ambient {
	readonly initialized = a || b;
}

class Overloads {
	constructor(a: string);
	constructor(a: number);
	constructor(a: unknown) {}

	method(a: string): void;
	method(a: number): void;
	method(a: unknown): void {}
}

abstract class Abstract {
	abstract get value(): string;
	abstract set value(next: string);
	abstract method(a: string): void;
}

// Type-only declarations are not scopes and must contribute no diagnostic. They
// are the negative control: if they ever started opening scopes, this snapshot
// would gain entries rather than silently accept them.
interface NotAScope {
	method(a: string): void;
	property: string;
}

type AlsoNotAScope = (a: string) => void;
