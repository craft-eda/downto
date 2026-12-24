-- A constant declaration without a value declares a deferred constant, and
-- only a package declaration may hold one (LRM 6.4.2.2): not an entity,
-- architecture, package body, subprogram, process, block or protected type
-- body. One declaration of several names is reported once.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:23..25: error[DT0223]: constant c0 has no value; only a package declaration can declare a deferred constant (LRM 6.4.2.2)
-- CHECK: t.vhd:83..85: error[DT0223]: constants c1, c2 have no value; only a package declaration can declare a deferred constant (LRM 6.4.2.2)
-- CHECK: t.vhd:182..184: error[DT0223]: constant c3 has no value; only a package declaration can declare a deferred constant (LRM 6.4.2.2)
-- CHECK: t.vhd:262..264: error[DT0223]: constant c4 has no value; only a package declaration can declare a deferred constant (LRM 6.4.2.2)
-- CHECK: t.vhd:347..349: error[DT0223]: constant c5 has no value; only a package declaration can declare a deferred constant (LRM 6.4.2.2)
-- CHECK: t.vhd:422..424: error[DT0223]: constant c6 has no value; only a package declaration can declare a deferred constant (LRM 6.4.2.2)
-- CHECK: t.vhd:554..556: error[DT0223]: constant c7 has no value; only a package declaration can declare a deferred constant (LRM 6.4.2.2)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  constant c0 : integer;
end entity;
architecture a of e is
  constant c1, c2 : integer;
  type pt is protected
  end protected;
  type pt is protected body
    constant c3 : integer;
  end protected body;
  function f return integer is
    constant c4 : integer;
  begin
    return c4;
  end function;
begin
  process is
    constant c5 : integer;
  begin
    wait;
  end process;
  b : block is
    constant c6 : integer;
  begin
  end block;
end architecture;
package p is
  constant d : integer;
end package;
package body p is
  constant c7 : integer;
  constant d : integer := 1;
end package body;
