package opcodes is
  constant OP_NOP  : natural := 0;
  constant OP_LOAD : natural;
  constant OP_JUMP : natural := 9;
end package opcodes;

package body opcodes is
  constant OP_LOAD : natural := 4;
end package body opcodes;

use work.opcodes.all;

entity op_class is
  port (
    opcode   : in  natural range 0 to 15;
    is_mem   : out bit;
    is_flow  : out bit
  );
end entity op_class;

architecture rtl of op_class is
begin
  decode : process (opcode) is
  begin
    is_mem  <= '0';
    is_flow <= '0';
    case opcode is
      when OP_NOP  => null;
      when OP_LOAD => is_mem <= '1';
      when OP_JUMP => is_flow <= '1';
      when others  => null;
    end case;
  end process decode;
end architecture rtl;
