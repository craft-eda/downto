library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity opcode_class is
  port (
    opcode : in  std_ulogic_vector(3 downto 0);
    is_alu : out std_ulogic;
    is_mem : out std_ulogic
  );
end entity opcode_class;

architecture rtl of opcode_class is
  signal opcode_num : natural range 0 to 15;
begin
  opcode_num <= to_integer(unsigned(opcode));

  classify : process (all) is
  begin
    is_alu <= '0';
    is_mem <= '0';
    case? opcode_num is
      when "0---" =>
        is_alu <= '1';
      when "100-" =>
        is_mem <= '1';
      when others =>
        null;
    end case?;
  end process classify;
end architecture rtl;
