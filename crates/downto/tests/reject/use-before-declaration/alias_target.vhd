library ieee;
use ieee.std_logic_1164.all;

entity instr_fields is
  port (
    clk    : in  std_ulogic;
    load   : in  std_ulogic;
    word   : in  std_ulogic_vector(31 downto 0);
    opcode : out std_ulogic_vector(6 downto 0);
    rd     : out std_ulogic_vector(4 downto 0);
    rs1    : out std_ulogic_vector(4 downto 0)
  );
end entity instr_fields;

architecture rtl of instr_fields is
  alias op_field  : std_ulogic_vector(6 downto 0) is instr(6 downto 0);
  signal instr    : std_ulogic_vector(31 downto 0) := (others => '0');
  alias rd_field  : std_ulogic_vector(4 downto 0) is instr(11 downto 7);
  alias rs1_field : std_ulogic_vector(4 downto 0) is instr(19 downto 15);
begin
  latch : process (clk) is
  begin
    if rising_edge(clk) and load = '1' then
      instr <= word;
    end if;
  end process latch;
  opcode <= op_field;
  rd     <= rd_field;
  rs1    <= rs1_field;
end architecture rtl;
