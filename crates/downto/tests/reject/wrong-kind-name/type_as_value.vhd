library ieee;
use ieee.std_logic_1164.all;

entity mode_reg is
  port (
    clk  : in  std_ulogic;
    rst  : in  std_ulogic;
    set  : in  std_ulogic;
    sel  : in  std_ulogic_vector(1 downto 0);
    mode : out std_ulogic_vector(1 downto 0)
  );
end entity mode_reg;

architecture rtl of mode_reg is
  subtype mode_t is std_ulogic_vector(1 downto 0);
  constant MODE_OFF : mode_t := "00";
  signal current    : mode_t := MODE_OFF;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        current <= mode_t;
      elsif set = '1' then
        current <= sel;
      end if;
    end if;
  end process;
  mode <= current;
end architecture rtl;
