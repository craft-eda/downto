library ieee;
use ieee.std_logic_1164.all;

entity req_sync is
  generic (CHANNELS : positive := 4);
  port (
    clk  : in  std_ulogic;
    req  : in  std_ulogic_vector(CHANNELS - 1 downto 0);
    sync : out std_ulogic_vector(CHANNELS - 1 downto 0)
  );
end entity req_sync;

architecture rtl of req_sync is
begin
  chan : for i in 0 to CHANNELS - 1 generate
    signal meta : std_ulogic := '0';
  begin
    stage : process (clk) is
    begin
      if rising_edge(clk) then
        meta <= req(i);
        sync(i) <= meta;
      end if;
      wait until req(i) = '1';
    end process stage;
  end generate chan;
end architecture rtl;
