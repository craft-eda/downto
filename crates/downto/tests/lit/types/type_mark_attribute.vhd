-- 'SUBTYPE of an object and 'ELEMENT of an array type or object are type
-- marks, and 'BASE may prefix another attribute (LRM 16.2.2, 16.2.3). The
-- generic type of a block with a generic map denotes its actual (LRM
-- 6.5.3); typing does not substitute it there and reports nothing. NVC
-- 1.23.1 and GHDL 6.1.0 accept the package and reject the block.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type bv is array (natural range <>) of bit;
  subtype e is bv'element;
  constant k : bv(0 to 1) := "01";
  subtype ks is k'subtype;
  subtype ke is k'element;
  constant l : integer := integer'base'left;
end package;
entity tm is
end entity;
architecture a of tm is
begin
  b : block is
    generic (type t);
    generic map (t => bit_vector(0 to 3));
    subtype el is t'element;
  begin
  end block;
end architecture;
