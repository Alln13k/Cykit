export const routes = ["accueil", "espaces", "outils", "environnements", "installations", "assistant", "a-propos", "reglages"] as const;
export type Route = (typeof routes)[number];

export function routeFromHash(hash: string): Route {
  return routes.find((route) => hash === `#${route}`) ?? "accueil";
}
