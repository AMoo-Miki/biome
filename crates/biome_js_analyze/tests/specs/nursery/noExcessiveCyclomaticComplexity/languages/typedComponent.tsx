// TSX, where a generic arrow needs the trailing comma and JSX and type syntax
// appear together.
interface Props {
	user?: { name?: string };
	isLoading: boolean;
}

export function Component({ user, isLoading }: Props) {
	return <div>{isLoading ? <Spinner /> : user?.name || "anonymous"}</div>;
}

export const Generic = <T,>({ items }: { items: T[] }) => (
	<ul>{items?.length ? items.map((item) => <li />) : null}</ul>
);

export class ClassComponent {
	props: Props = { isLoading: false };

	render(): JSX.Element {
		return <div>{this.props.user?.name ?? "anonymous"}</div>;
	}
}
