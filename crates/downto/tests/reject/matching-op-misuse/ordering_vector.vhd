library ieee;
use ieee.std_logic_1164.all;

entity threshold_cmp is
  port (
    level : in  std_ulogic_vector(7 downto 0);
    limit : in  std_ulogic_vector(7 downto 0);
    alarm : out std_ulogic
  );
end entity threshold_cmp;

architecture rtl of threshold_cmp is
  signal over : std_ulogic;
begin
  over  <= limit ?< level;
  alarm <= over;

  check : process (all) is
  begin
    if is_x(level) then
      report "undefined level" severity warning;
    end if;
  end process check;
end architecture rtl;
