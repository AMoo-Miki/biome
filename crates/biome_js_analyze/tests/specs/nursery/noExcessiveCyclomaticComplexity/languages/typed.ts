// TypeScript. Type annotations, generics, and type-level constructs carry no
// complexity; only the value-level branches count.
export function typed<T>(a: T | undefined, b: T): T {
	return a ?? b;
}

export const arrow = <T,>(a: T | null, b: T): T => a || b;

// A conditional *type* is not a conditional expression, so this scores one.
type Conditional<T> = T extends string ? "yes" : "no";

export function annotated(a?: string, b: string = "default"): string {
	return a ?? b;
}

// A declared overload and a declared function have no body and score one.
export function overloaded(a: string): string;
export function overloaded(a: number): number;
export function overloaded(a: unknown): unknown {
	return typeof a === "string" ? a : a;
}

declare function declared(a: string): void;

export class Typed {
	// A constructor parameter property with a default counts the default.
	constructor(private readonly value: string = "x") {}

	// An overload signature in a class has no body and scores one.
	method(a: string): void;
	method(a: number): void;
	method(a: unknown): void {
		if (a) {
			return;
		}
	}

	get typed(): string {
		return this.value || "y";
	}

	set typed(next: string) {
		this.value = next || "z";
	}

	field: string | undefined = a || b;
}

export abstract class Abstract {
	abstract abstractMethod(a: string): void;
}

// A non-null assertion and a satisfies expression are free.
export function assertions(a?: { b?: string }) {
	return a!.b! satisfies string | undefined;
}
