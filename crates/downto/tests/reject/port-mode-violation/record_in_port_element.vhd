library ieee;
use ieee.std_logic_1164.all;

package apb_types is
  type apb_req is record
    sel   : std_ulogic;
    write : std_ulogic;
    addr  : std_ulogic_vector(7 downto 0);
    wdata : std_ulogic_vector(31 downto 0);
    ack   : std_ulogic;
  end record;
  type apb_resp is record
    ready : std_ulogic;
    rdata : std_ulogic_vector(31 downto 0);
  end record;
end package apb_types;

library ieee;
use ieee.std_logic_1164.all;
use work.apb_types.all;

entity apb_slave is
  port (
    clk  : in  std_ulogic;
    req  : in  apb_req;
    resp : out apb_resp
  );
end entity apb_slave;

architecture rtl of apb_slave is
  signal scratch : std_ulogic_vector(31 downto 0) := (others => '0');
begin
  access_reg : process (clk) is
  begin
    if rising_edge(clk) then
      resp.ready <= '0';
      if req.sel = '1' then
        if req.write = '1' then
          scratch <= req.wdata;
        end if;
        req.ack <= '1';
      end if;
    end if;
  end process access_reg;
  resp.rdata <= scratch;
end architecture rtl;
