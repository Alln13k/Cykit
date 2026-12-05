import type { Copy } from "./copy.ts";
import { RustDashboardView } from "./Notebook.tsx";

// Transitional mount only: rendering, statistics and actions are implemented in Rust.
export function Dashboard({ labels, weeklyGoal }: { labels: Copy; weeklyGoal?: number }) {
  return <RustDashboardView english={labels.nav.accueil === "Home"} weeklyGoal={weeklyGoal ?? 120} />;
}
