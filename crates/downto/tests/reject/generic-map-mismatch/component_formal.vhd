library ieee;
use ieee.std_logic_1164.all;

entity sync_ff is
  generic (STAGES : positive := 2);
  port (clk : in std_ulogic; d : in std_ulogic; q : out std_ulogic);
end entity sync_ff;

architecture rtl of sync_ff is
  signal chain : std_ulogic_vector(1 to STAGES) := (others => '0');
begin
  shift : process (clk) is
  begin
    if rising_edge(clk) then
      chain <= d & chain(1 to STAGES - 1);
    end if;
  end process shift;
  q <= chain(STAGES);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity irq_sync is
  port (clk : in std_ulogic; irq_async : in std_ulogic; irq : out std_ulogic);
end entity irq_sync;

architecture rtl of irq_sync is
  component sync_ff is
    generic (STAGES : positive := 2);
    port (clk : in std_ulogic; d : in std_ulogic; q : out std_ulogic);
  end component sync_ff;
begin
  u_sync : component sync_ff
    generic map (DEPTH => 3)
    port map (clk => clk, d => irq_async, q => irq);
end architecture rtl;
