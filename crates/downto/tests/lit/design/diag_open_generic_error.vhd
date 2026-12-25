-- The index range a generic takes from its value is as unknown as the value,
-- and an error explains both; a port that reads the range has the same
-- explanation (DS-4, DS-12, LRM 5.3.2.2, 6.5.6.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK:   type [[V:[0-9]+]]: bit_vector = std.standard.bit_vector array (type {{[0-9]+}} range unknown 0) of type
-- CHECK-NEXT:   unknown 0: the value of generic image: error, DT0400 at
-- CHECK-NEXT:   unknown 1: the subtype of port d: error, DT0400 at
-- CHECK-NEXT:   generic image : type [[V]] = unknown 0 at
-- CHECK-NEXT:   port d : in unknown 1, unresolved at
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package kinds is
  function ones (n : natural) return bit_vector;
end package;
package body kinds is
  function ones (n : natural) return bit_vector is
    variable v : bit_vector(1 to n) := (others => '1');
  begin
    return v;
  end function;
end package body;
use work.kinds.all;
entity top is
  generic (
    image : bit_vector := ones(2 - 3));
  port (
    d : in bit_vector(image'range));
end entity;
architecture rtl of top is
begin
end architecture;
