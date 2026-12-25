-- The cause of an unknown is the error it depends on, however far: in the
-- full declaration of a deferred constant, or in the generic map of the
-- package instance a type is seen through. Errors in other declarations
-- explain nothing here (DS-12, LRM 4.8, 4.9).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK:   unknown 0: the value of generic n: error, DT0402 at t.vhd:{{[0-9.]+}}: division by zero
-- CHECK-NEXT:   unknown 1: the subtype of port d: error, DT0402 at
-- CHECK-NEXT:   unknown 2: the subtype of port e: error, DT0400 at
-- CHECK-NEXT:   unknown 3: the subtype of port f: error, DT0311 at
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package other is
  constant unused : bit := 7;
end package;
package p is
  type ft is file of bit;
  constant c : integer;
end package;
package body p is
  constant c : integer := 1 / 0;
end package body;
package sized is
  generic (size : positive);
  subtype t is bit_vector(size - 1 downto 0);
end package;
package i1 is new work.sized generic map (size => 0);
use work.i1.all;
entity top is
  generic (
    n : integer := work.p.c);
  port (
    d : in bit_vector(n downto 0);
    e : in t;
    f : in work.p.ft);
end entity;
architecture rtl of top is
begin
end architecture;
