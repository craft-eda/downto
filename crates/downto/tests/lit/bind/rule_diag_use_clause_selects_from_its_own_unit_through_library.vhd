-- A primary unit is not in its library before its end (LRM 12.3 a, 13.5), so
-- a use clause in it cannot select from it through the library name, at any
-- depth. The name of the unit alone can be the prefix (LRM 8.3), and so can
-- the library name in the secondary unit.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: e.vhd:72..73: error[DT0211]: design unit work.p depends on itself
-- CHECK: e.vhd:120..121: error[DT0211]: design unit work.p depends on itself
-- CHECK: e.vhd:337..338: error[DT0211]: design unit work.e depends on itself
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  package i is
    constant k : integer := 1;
    use work.p.i.k;
    use p.i.k;
  end package;
  use work.p.i.all;
  use p.i.all;
end package;
package body p is
  use work.p.i.k;
  constant y : integer := k;
end package body;
entity e is
  package i is
    constant k : integer := 1;
  end package;
  use e.i.k;
  use work.e.i.k;
end entity;
architecture a of e is
  use work.e.i.k;
  constant y : integer := k;
begin
end architecture;
