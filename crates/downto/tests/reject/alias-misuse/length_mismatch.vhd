library ieee;
use ieee.std_logic_1164.all;

entity eth_header is
  port (
    frame     : in  std_ulogic_vector(111 downto 0);
    is_ipv4   : out std_ulogic;
    broadcast : out std_ulogic
  );
end entity eth_header;

architecture rtl of eth_header is
  alias dst_mac   : std_ulogic_vector(47 downto 0) is frame(111 downto 64);
  alias src_mac   : std_ulogic_vector(47 downto 0) is frame(63 downto 16);
  alias ethertype : std_ulogic_vector(15 downto 0) is frame(15 downto 4);
begin
  is_ipv4   <= '1' when ethertype = x"0800" else '0';
  broadcast <= and dst_mac;

  check : process (all) is
  begin
    if src_mac(40) = '1' then
      report "multicast source address" severity warning;
    end if;
  end process check;
end architecture rtl;
