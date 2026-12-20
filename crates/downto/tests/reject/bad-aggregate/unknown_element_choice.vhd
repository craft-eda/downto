library ieee;
use ieee.std_logic_1164.all;

package bus_types is
  type write_req_t is record
    addr : std_ulogic_vector(11 downto 0);
    data : std_ulogic_vector(31 downto 0);
    strb : std_ulogic_vector(3 downto 0);
  end record;
end package bus_types;

library ieee;
use ieee.std_logic_1164.all;
use work.bus_types.all;

entity reg_init is
  port (clk : in std_ulogic; req : out write_req_t);
end entity reg_init;

architecture rtl of reg_init is
  constant IDLE_REQ : write_req_t := (addr => x"000", datum => x"0000_0000", strb => "0000");
begin
  drive : process (clk) is
  begin
    if rising_edge(clk) then
      req <= IDLE_REQ;
    end if;
  end process drive;
end architecture rtl;
