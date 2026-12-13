function fld() {
  let p = 'a';
  class C {
    x = p;
  }
  p = 'b';
  const c = new C();
  sink(c.x);
}
function fld2() {
  let p = 'a';
  class C {
    #h = p;
    get() {
      return this.#h;
    }
  }
  p = 'b';
  sink(new C().get());
}
function fld3() {
  var p = 'a';
  const C = class {
    x = (sink(p), 1);
  };
  p = 'b';
  new C();
}
function fld4() {
  let p = 'a';
  class C {
    x = p;
  }
  p = 'b';
  p = 'c';
  sink(new C().x);
}
function ctor() {
  let p = 'a';
  class C {
    constructor() {
      this.x = p;
    }
  }
  p = 'b';
  sink(new C().x);
}
fld(); fld2(); fld3(); fld4(); ctor();
