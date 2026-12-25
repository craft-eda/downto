library ieee;
use ieee.std_logic_1164.all;

entity bus_decode is
  port (
    addr  : in  std_logic_vector(1 downto 0);
    space : out bit
  );
end entity;

architecture rtl of bus_decode is
begin
  decode : process (all)
  begin
    case? addr is
      when "0-" => space <= '0';
      when "1-" => space <= '1';
    end case?;
  end process;
end architecture;
