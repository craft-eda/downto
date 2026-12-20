library ieee;
use ieee.std_logic_1164.all;

entity status_latch is
  port (
    load   : in  std_ulogic;
    status : in  std_ulogic_vector(3 downto 0);
    held   : out std_ulogic_vector(3 downto 0)
  );
end entity status_latch;

architecture rtl of status_latch is
  signal snapshot : std_ulogic_vector(3 downto 0) := (others => '0');
begin
  snapshot <= guarded status;
  held <= snapshot;

  observe : process (snapshot) is
  begin
    if snapshot = "1111" then
      report "all status bits set" severity note;
    end if;
  end process observe;
end architecture rtl;
