interface CardProps {
  title: string;
  previous?: number; // !prop_ignored
  onDelete?: () => void;
}

export function Card({ title, onDelete }: CardProps) {
  return <button onClick={onDelete}>{title}</button>;
}

export function Rest({ title, ...rest }: CardProps) {
  return <button {...rest}>{title}</button>;
}

export function Page() {
  return (
    <main>
      <Card title="a" onDelete={() => {}} />
      <Card
        title="b"
        previous={1}
      />
      <Card title="d" previous={2} />
      <Rest title="c" previous={1} />
    </main>
  );
}
