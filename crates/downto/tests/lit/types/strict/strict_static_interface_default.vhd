-- Under --strict, static defaults report nothing: a literal, a deferred
-- constant (globally static, LRM 9.4.3), a generic in an expression and
-- the default of a port.
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: procedure work.e(a).q : [std.standard.integer]
-- CHECK: parameter work.p(body).step.m : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant base : integer;
  procedure step (n : integer := base; m : integer := 4);
end;
package body p is
  constant base : integer := 1;
  procedure step (n : integer := base; m : integer := 4) is begin end;
end;
entity e is
  generic (g : integer := 2);
  port (d : in bit := '0');
end;
architecture a of e is
  procedure q (n : integer := g * 2) is begin end;
begin
end;
