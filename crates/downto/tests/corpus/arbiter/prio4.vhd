library ieee;
use ieee.std_logic_1164.all;

-- Reference four-way priority encoder written with matching case.
entity prio4 is
  port (
    req   : in  std_ulogic_vector(3 downto 0);
    grant : out std_ulogic_vector(3 downto 0);
    index : out natural range 0 to 3;
    any   : out std_ulogic
  );
end entity prio4;

architecture rtl of prio4 is
begin
  process (all) is
  begin
    any <= '1';
    case? req is
      when "---1" => grant <= "0001"; index <= 0;
      when "--10" => grant <= "0010"; index <= 1;
      when "-100" => grant <= "0100"; index <= 2;
      when "1000" => grant <= "1000"; index <= 3;
      when others => grant <= "0000"; index <= 0; any <= '0';
    end case?;
  end process;
end architecture rtl;
