-- A generic that reads a deferred constant to which elaboration gives no
-- value is unsupported: the design is legal, and the warning that says why
-- the constant has no value is no error to cite (DS-12, LRM 4.8, 4.9).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK:   unknown 0: the value of generic n: unsupported, DT0600 at
-- CHECK-NEXT:   unknown 1: the subtype of port d: unsupported, DT0600 at
-- CHECK-NEXT:   generic n : type {{[0-9]+}} = unknown 0 at
-- CHECK-NEXT:   port d : in unknown 1, unresolved at
-- CHECK: warning[DT0600]: the value of generic n is not evaluated
-- CHECK: warning[DT0470]: k is not known
-- CHECK-NOT: error
-- FILE: t.vhd
package a is
  generic (w : natural);
  constant k : natural;
end package;
package b is
  generic (w : natural);
  constant k : natural;
end package;
package body a is
  package ib is new work.b generic map (w => w + 1);
  constant k : natural := ib.k;
end package body;
package body b is
  package ia is new work.a generic map (w => w + 1);
  constant k : natural := ia.k;
end package body;
package s is new work.a generic map (w => 1);
entity top is
  generic (
    n : natural := work.s.k);
  port (
    d : in bit_vector(n downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
