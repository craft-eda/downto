library ieee;
use ieee.std_logic_1164.all;

entity uart_tx is
  generic (BAUD_DIV : positive := 868);
  port (
    clk   : in  std_ulogic;
    start : in  std_ulogic;
    data  : in  std_ulogic_vector(7 downto 0);
    txd   : out std_ulogic;
    busy  : out std_ulogic
  );
end entity uart_tx;

architecture rtl of uart_tx is
  signal shreg : std_ulogic_vector(9 downto 0) := (others => '1');
  signal count : natural range 0 to BAUD_DIV - 1 := 0;
  signal bits  : natural range 0 to 10 := 0;
begin
  send : process (clk) is
  begin
    if rising_edge(clk) then
      if bits = 0 and start = '1' then
        shreg <= '1' & data & '0';
        bits  <= 10;
      elsif bits /= 0 and count = BAUD_DIV - 1 then
        shreg <= '1' & shreg(9 downto 1);
        bits  <= bits - 1;
      end if;
      count <= 0 when count = BAUD_DIV - 1 or bits = 0 else count + 1;
    end if;
  end process send;
  txd  <= shreg(0);
  busy <= '1' when bits /= 0 else '0';
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity console is
  port (clk, go : in std_ulogic; byte : in std_ulogic_vector(7 downto 0); txd, busy : out std_ulogic);
end entity console;

architecture rtl of console is
  component uart_tx is
    port (
      clk, start : in std_ulogic;
      data       : in std_ulogic_vector(7 downto 0);
      txd, busy  : out std_ulogic
    );
  end component uart_tx;
  for tx0 : uart_tx use entity work.uart_tx(rtl)
    port map (clk => clk, start => start, data => data, txd => txd, busy => ready);
begin
  tx0 : component uart_tx port map (clk => clk, start => go, data => byte, txd => txd, busy => busy);
end architecture rtl;
