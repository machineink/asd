import { UnstyledButton, useComputedColorScheme, useMantineColorScheme } from "@mantine/core";
import { Heading, PROJECT, Said } from "./parts.tsx";
import { Agents } from "./pages/agents.tsx";
import { Item } from "./pages/item.tsx";
import { Mission } from "./pages/mission.tsx";
import { Overview } from "./pages/overview.tsx";
import { Quality } from "./pages/quality.tsx";
import { To, usePath } from "./route.tsx";

const PAGES = [
  ["/", "Overview"],
  ["/agents", "Agents"],
  ["/quality", "Quality"],
] as const;

function Page({ path }: { path: string }) {
  const [, kind, raw] = path.split("/");
  let id: string | undefined;
  try {
    id = raw && decodeURIComponent(raw);
  } catch {
    // Not an address this wrote.
  }
  if (path === "/") return <Overview />;
  if (path === "/agents") return <Agents />;
  if (path === "/quality") return <Quality />;
  // A page starts afresh for each item.
  if (kind === "missions" && id) return <Mission key={id} id={id} />;
  if (kind === "items" && id) return <Item key={id} id={id} />;
  return (
    <>
      <Heading title="No such page" />
      <p>
        <To to="/">See everything here</To>.
      </p>
    </>
  );
}

function Scheme() {
  const { setColorScheme } = useMantineColorScheme();
  const other = useComputedColorScheme("light", { getInitialValueInEffect: false }) === "dark" ? "light" : "dark";
  return <UnstyledButton onClick={() => setColorScheme(other)}>Switch to {other}</UnstyledButton>;
}

export function App() {
  const path = usePath();
  return (
    <div className="page">
      <a className="skip" href="#main">
        Skip to the content
      </a>
      <header>
        <span className="mark">
          <Said>{PROJECT}</Said>
        </span>
        <nav aria-label="Pages">
          {PAGES.map(([to, name]) => (
            <To key={to} to={to} aria-current={path === to ? "page" : undefined}>
              {name}
            </To>
          ))}
        </nav>
      </header>
      <main id="main" tabIndex={-1}>
        <Page path={path} />
      </main>
      <footer>
        <span>This view only reads. People decide at a terminal, and agents work through the command line.</span>
        <span>
          <a href="/licenses.txt">Licences</a> <Scheme />
        </span>
      </footer>
    </div>
  );
}
