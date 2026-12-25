-- The length of an element or a slice of a constant is locally static where
-- its subtype is, also when the value of the constant is only globally static,
-- as one with a literal of type TIME (LRM 9.4.2 a, f; 9.4.3 e).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK:   constant z : global subtype local
-- CHECK:   constant y : local subtype local
-- CHECK:   constant g : global subtype global
-- CHECK:   constant n1 : local subtype local
-- CHECK:   constant n2 : local subtype local
-- CHECK:   constant n3 : local subtype local
-- CHECK:   constant n4 : global subtype local
-- CHECK:   constant n5 : local subtype local
-- FILE: t.vhd
package p is
  type rec is record a : bit_vector(1 to 3); b : natural; t : time; end record;
  type arr is array (natural range <>) of bit_vector(1 to 3);
  constant z : rec := (b => 1, a => "010", t => 3 ns);
  constant y : arr(1 to 2) := (1 to 2 => "011");
  constant g : bit_vector := bit_vector'("01") & bit'val(time'pos(1 fs));
  constant n1 : natural := z.a'length;
  constant n2 : natural := z.a(1 to 2)'length;
  constant n3 : natural := y(1)'length;
  constant n4 : natural := g'length;
  constant n5 : natural := g(0 to 1)'length;
end package;
