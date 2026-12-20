library ieee;
use ieee.std_logic_1164.all;

package alu_types is
  type alu_op is (OP_ADD, OP_SUB, OP_AND, OP_OR, OP_XOR, OP_PASS);
end package alu_types;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.alu_types.all;

entity tiny_alu is
  port (
    op     : in  alu_op;
    a, b   : in  unsigned(7 downto 0);
    result : out unsigned(7 downto 0)
  );
end entity tiny_alu;

architecture rtl of tiny_alu is
begin
  with op select
    result <= a + b   when OP_ADD,
              a - b   when OP_SUB,
              a and b when OP_AND,
              a or b  when OP_OR,
              a xor b when OP_XOR;
end architecture rtl;
