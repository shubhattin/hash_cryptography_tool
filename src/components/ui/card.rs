//! Card (rust-ui `card`, shadcn-svelte classes).

clx! {Card, div, "group/card flex flex-col gap-(--card-spacing) overflow-hidden rounded-xl bg-card py-(--card-spacing) text-sm text-card-foreground shadow-sm ring-1 ring-foreground/5 [--card-spacing:--spacing(5)] data-[size=sm]:[--card-spacing:--spacing(4)] dark:ring-foreground/10"}
clx! {CardHeader, div, "group/card-header @container/card-header grid auto-rows-min items-start gap-1.5 px-(--card-spacing) [.border-b]:pb-(--card-spacing)"}
clx! {CardTitle, div, "text-base font-semibold"}
clx! {CardDescription, p, "text-sm text-muted-foreground"}
clx! {CardContent, div, "px-(--card-spacing)"}
clx! {CardFooter, div, "flex items-center px-(--card-spacing) [.border-t]:pt-(--card-spacing)"}
