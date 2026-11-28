use leptos::prelude::*;
use leptos_ui::variants;

variants! {
    Badge {
        base: "inline-flex items-center border transition-colors focus:outline-hidden focus:ring-2 focus:ring-ring focus:ring-offset-2 w-fit",
        variants: {
            variant: {
                Default: "border-transparent shadow bg-primary text-primary-foreground hover:bg-primary/80",
                Secondary: "border-transparent bg-secondary text-secondary-foreground hover:bg-secondary/80",
                Accent: "border-transparent bg-accent text-accent-foreground hover:bg-accent/80",
                Muted: "border-transparent bg-muted text-muted-foreground hover:bg-muted/80",
                Destructive: "border-transparent shadow bg-destructive text-destructive-foreground hover:bg-destructive/80",
                Outline: "text-foreground",
                Success: "border-transparent bg-success-light text-success-dark hover:bg-success-light/80",
                Warning: "border-transparent bg-warning-light text-warning-dark hover:bg-warning-light/80",
                Info: "border-transparent bg-info-light text-info-dark hover:bg-info-light/80",
                // Site: the outlined technology tag.
                Tag: "border-border bg-transparent text-muted-foreground",
            },
            size: {
                Default: "px-2.5 py-0.5 text-xs font-semibold rounded-md",
                Sm: "px-1.5 py-0.5 text-[10px] font-semibold rounded-md",
                Lg: "px-3 py-1 text-sm font-semibold rounded-md",
                Tag: "px-3 py-1 type-caption rounded-full",
            }
        },
        component: {
            element: span
        }
    }
}
