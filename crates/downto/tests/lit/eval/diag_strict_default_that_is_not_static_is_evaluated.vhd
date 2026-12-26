-- Under --strict, the defaults that are not static are DT0902 errors,
-- and the values are those of the default mode: strict mode does not
-- change how a default is evaluated. That b names a parameter of its own list
-- is an error in both (LRM 6.5.6.1).
-- RUN: not downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).k1 = 42
-- CHECK-NEXT:   constant work.e(a).k2 : deferred (subprogram)
-- CHECK-NEXT:   constant work.e(a).k3 = 10
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: t.vhd:81..85: error[DT0902]: the default expression of an interface object is not static, as seed is an impure function: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:145..146: error[DT0225]: parameter a is named in a declaration of its own parameter list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NEXT: t.vhd:145..150: error[DT0902]: the default expression of an interface object is not static, as a is a parameter: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:374..375: error[DT0225]: parameter a is named in a declaration of its own parameter list, which only a generic list allows (LRM 6.5.6.1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  impure function seed return integer;
  function h (n : integer := seed) return integer;
  function g (a : integer; b : integer := a + 1) return integer;
end;
package body p is
  impure function seed return integer is begin return 21; end;
  function h (n : integer := seed) return integer is begin return 2 * n; end;
  function g (a : integer; b : integer := a + 1) return integer is begin return a + b; end;
end;
use work.p.all;
entity e is end;
architecture a of e is
  constant k1 : integer := h;
  constant k2 : integer := g(3);
  constant k3 : integer := h(5);
begin
end;
