-- The default expression of an interface object is a static expression
-- (LRM 6.5.2). One that is not static is DT0902, a warning by default; it
-- is reported at the declaration only, not again at the body that repeats
-- it, and the default is typed and evaluated as usual.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: function work.p.seed : [return std.standard.integer]
-- CHECK-NEXT: procedure work.p.step : [std.standard.integer]
-- CHECK-NEXT: parameter work.p.step.n : std.standard.integer
-- CHECK-NEXT: procedure work.p.stay : [std.standard.integer]
-- CHECK: parameter work.p(body).stay.n : std.standard.integer
-- CHECK-NEXT: t.vhd:85..89: warning[DT0902]: the default expression of an interface object is not static, as seed is an impure function: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  impure function seed return integer;
  procedure step (n : integer := seed);
  procedure stay (n : integer := 4);
end;
package body p is
  impure function seed return integer is begin return 1; end;
  procedure step (n : integer := seed) is begin end;
  procedure stay (n : integer := 4) is begin end;
end;
