library ieee;
use ieee.std_logic_1164.all;

package reset_values is
  type reg_file_t is array (0 to 7) of std_ulogic_vector(15 downto 0);
  constant RESET_REGS : reg_file_t := (others => x"0000", 0 => x"C0DE");
end package reset_values;

library ieee;
use ieee.std_logic_1164.all;
use work.reset_values.all;

entity regs is
  port (
    clk, rst : in  std_ulogic;
    sel      : in  natural range 0 to 7;
    rdata    : out std_ulogic_vector(15 downto 0)
  );
end entity regs;

architecture rtl of regs is
  signal file_r : reg_file_t := RESET_REGS;
begin
  rdata <= file_r(sel);
  reset : process (clk) is
  begin
    if rising_edge(clk) and rst = '1' then
      file_r <= RESET_REGS;
    end if;
  end process reset;
end architecture rtl;
