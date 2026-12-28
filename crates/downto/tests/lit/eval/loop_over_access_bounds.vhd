-- The bounds of a discrete range can be attributes of an access value, which are those
-- of the array it designates (LRM 8.1, 16.2.3).
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: constant work.p.a = 5
-- CHECK: constant work.top(rtl).c = 10
-- CHECK: constant work.top(rtl).d = 4321
-- CHECK-NOT: error
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package p is
  function sum(n : natural) return integer;
  function down(n : natural) return integer;
  constant a : integer := 5;
end package;
package body p is
  type vec is array (natural range <>) of integer;
  type vec_ptr is access vec;
  function sum(n : natural) return integer is
    variable v : vec_ptr := new vec(1 to n);
    variable s : integer := 0;
  begin
    for k in v'low to v'high loop s := s + k; end loop;
    return s;
  end function;
  function down(n : natural) return integer is
    variable v : vec_ptr := new vec(1 to n);
    variable s : integer := 0;
  begin
    for k in v.all'right downto v'left loop s := 10 * s + k; end loop;
    return s;
  end function;
end package body;
entity top is
end entity;
architecture rtl of top is
  constant c : integer := work.p.sum(4);
  constant d : integer := work.p.down(4);
begin
end architecture;
