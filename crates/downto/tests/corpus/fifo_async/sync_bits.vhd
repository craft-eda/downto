library ieee;
use ieee.std_logic_1164.all;

entity sync_bits is
  generic (
    WIDTH  : positive := 1;
    STAGES : positive range 2 to 4 := 2
  );
  port (
    clk : in  std_ulogic;
    d   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    q   : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity sync_bits;

architecture rtl of sync_bits is
  type chain_t is array (1 to STAGES) of std_ulogic_vector(WIDTH - 1 downto 0);
  signal chain : chain_t := (others => (others => '0'));
  attribute async_reg : boolean;
  attribute async_reg of chain : signal is true;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      chain <= d & chain(1 to STAGES - 1);
    end if;
  end process;
  q <= chain(STAGES);
end architecture rtl;
