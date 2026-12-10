export type greeting = {
    version: string,
    greet: (who: string) -> string,
}

declare require: ((path: "@greeting") -> greeting)
