-- Of several errors an unknown depends on, the nearest is its cause: one in
-- the constant a generic names before one in the constant that constant
-- names, and the one of the package instance that declares a type before
-- another in a use clause. An error in the default of a port is no cause of
-- its unknown subtype, and an expression that only the strict mode reports
-- is no cause at all (DS-12).
-- RUN: not downto design --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK:   unknown 0: the value of generic n: error, DT0402 at t.vhd:[[NEAR:[0-9]+]]..
-- CHECK-NEXT:   unknown 1: the value of generic m: error, DT0402 at t.vhd:[[DEEP:[0-9]+]]..
-- CHECK-NEXT:   unknown 2: the subtype of port d: error, DT0402 at t.vhd:[[DEEP]]..
-- CHECK-NEXT:   unknown 3: the subtype of port e: error, DT0400 at
-- CHECK-SAME: value 0 is outside
-- CHECK: t.vhd:[[DEEP]]..{{[0-9]+}}: error[DT0402]
-- CHECK: t.vhd:[[NEAR]]..{{[0-9]+}}: error[DT0402]
-- CHECK: error[DT0906]
-- CHECK: value -1 is outside
-- CHECK: error[DT0302]
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package p is
  constant deep : integer := 1 / 0;
  constant far : integer := deep;
  constant near : integer := 1 mod 0;
  constant marks : bit_vector(0 to 1) := ((others => '1'));
  function size (v : bit_vector) return integer;
end package;
package body p is
  function size (v : bit_vector) return integer is
  begin
    return v'length;
  end function;
end package body;
package other is
  generic (width : positive);
end package;
package sized is
  generic (width : positive);
  subtype t is bit_vector(width - 1 downto 0);
end package;
package i0 is new work.other generic map (width => -1);
package i1 is new work.sized generic map (width => 0);
use work.i0.all;
use work.i1.t;
use work.p.all;
entity top is
  generic (
    n : integer := near + far;
    m : integer := size(marks) + far);
  port (
    d : in bit_vector(m downto 0) := 7;
    e : in t);
end entity;
architecture rtl of top is
begin
end architecture;
