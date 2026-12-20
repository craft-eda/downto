library ieee;
use ieee.std_logic_1164.all;

entity config_reg is
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    we    : in  std_ulogic;
    wdata : in  std_ulogic_vector(7 downto 0);
    q     : out std_ulogic_vector(7 downto 0)
  );
end entity config_reg;

architecture rtl of config_reg is
  signal value : std_ulogic_vector(7 downto 0);
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        value <= work.defaults;
      elsif we = '1' then
        value <= wdata;
      end if;
    end if;
  end process;
  q <= value;
end architecture rtl;
