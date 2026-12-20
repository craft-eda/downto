library ieee;
use ieee.std_logic_1164.all;

entity mux4 is
  generic (WIDTH : positive := 16);
  port (
    sel : in  std_ulogic_vector(1 downto 0);
    a   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    b   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    c   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    d   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    y   : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity mux4;

architecture rtl of mux4 is
begin
  pick : process (all) is
  begin
    case sel is
      when "00" => y <= a;
      when "01" => y <= b;
      when "10" => y <= c;
      when others => y <= d;
    end case;
    wait for 1 ns;
  end process pick;
end architecture rtl;
