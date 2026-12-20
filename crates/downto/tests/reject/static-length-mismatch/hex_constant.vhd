library ieee;
use ieee.std_logic_1164.all;

package eth_consts is
  constant ETHERTYPE_IPV4 : std_ulogic_vector(15 downto 0) := x"0800";
  constant ETHERTYPE_ARP  : std_ulogic_vector(15 downto 0) := x"0806";
  constant ETHERTYPE_VLAN : std_ulogic_vector(15 downto 0) := x"81000";
end package eth_consts;

library ieee;
use ieee.std_logic_1164.all;
use work.eth_consts.all;

entity eth_classifier is
  port (
    ethertype : in  std_ulogic_vector(15 downto 0);
    is_ip     : out std_ulogic;
    is_vlan   : out std_ulogic
  );
end entity eth_classifier;

architecture rtl of eth_classifier is
begin
  is_ip   <= '1' when ethertype = ETHERTYPE_IPV4 else '0';
  is_vlan <= '1' when ethertype = ETHERTYPE_VLAN else '0';
end architecture rtl;
