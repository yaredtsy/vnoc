export const add = (a: number, b: number) => a + b;
const viaFunction = function () {};
const Dynamic = class {};
const named = function inner() {};
run(function step() {});

class Holder {
  handle = () => {};
  static make = function () {};
  Inner = class {};
}

function outer() {
  const helper = () => {};
  function nested() {}
}

let reassignable = () => {};
const wrapped = (() => {});
