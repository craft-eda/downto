library ieee;
use ieee.std_logic_1164.all;

package ipv4 is
  type header_t is record
    version : std_ulogic_vector(3 downto 0);
    ihl     : std_ulogic_vector(3 downto 0);
    tos     : std_ulogic_vector(7 downto 0);
  end record;
end package ipv4;

library ieee;
use ieee.std_logic_1164.all;
use work.ipv4.all;

entity ip_version is
  port (
    clk     : in  std_ulogic;
    hdr     : in  header_t;
    version : out std_ulogic_vector(3 downto 0)
  );
end entity ip_version;

architecture rtl of ip_version is
begin
  check : process (clk) is
  begin
    if rising_edge(clk) then
      version <= hdr(3 downto 0);
    end if;
  end process check;
end architecture rtl;
