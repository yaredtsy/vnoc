import { wrap, named, memo } from "./wrappers";

declare function run(): void;

/** Notes one event. */
const record = named("record")(function* (event: string) {
  run();
  function inner() {}
});

const save = wrap(() => {
  run();
});

const Row = memo(wrap(() => run()));

class Panel {
  onSave = wrap(() => {
    run();
  });
}

function make() {
  const load = wrap(() => {
    run();
  });
  return {
    load,
    clear: () => {
      run();
    },
  };
}

const pick = wrap((s: { a: number }) => s.a);
const total = [1, 2].map((x) => x + 1);
