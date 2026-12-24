-- An uninstantiated package can be instantiated by another package and its
-- body, and a nested one in the region that declares it, after its body (LRM
-- 4.9): the place is not inside the package.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (k : integer);
  function f return integer;
end package;
package body g is
  function f return integer is
  begin
    return k;
  end function;
end package body;
package h is
  generic (k : integer);
  package i is new work.g generic map (k => k);
  function f return integer;
end package;
package body h is
  package j is new work.g generic map (k => 2);
  function f return integer is
  begin
    return i.f + j.f;
  end function;
end package body;
entity e is
end entity;
architecture a of e is
  package n is
    generic (k : integer);
    constant c : integer := k;
  end package n;
  package i is new n generic map (k => 1);
begin
end architecture;
