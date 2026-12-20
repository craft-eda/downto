library ieee;
use ieee.std_logic_1164.all;

entity crc_feed is
  port (
    clk   : in  std_ulogic;
    data  : in  std_ulogic_vector(7 downto 0);
    shreg : out bit_vector(7 downto 0)
  );
end entity crc_feed;

architecture rtl of crc_feed is
begin
  load : process (clk) is
  begin
    if rising_edge(clk) then
      shreg <= bit_vector(data);
    end if;
  end process load;
end architecture rtl;

-- The CRC engine works on bit_vector to keep its model two-valued; the
-- incoming byte comes from the std_ulogic pin interface.
