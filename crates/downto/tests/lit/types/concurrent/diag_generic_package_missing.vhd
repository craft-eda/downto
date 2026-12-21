-- A generic package needs an actual (LRM 6.5.6.2). NVC 1.23.1 and GHDL
-- 6.1.0 reject the instance.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:289..297: error[DT0351]: generic q has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (n : integer);
end package;
entity sub is
  generic (package q is new work.gp generic map (<>));
end;
architecture a of sub is
begin
end;
entity e is
end;
architecture a of e is
begin
  -- A generic package has no default here, so it needs an actual.
  u1 : entity work.sub;
end;
