library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity beat_counter is
  generic (LANES : positive := 4);
  port (clk : in std_ulogic; beat : in std_ulogic_vector(LANES - 1 downto 0); total : out unsigned(7 downto 0));
end entity beat_counter;

architecture rtl of beat_counter is
  signal count : unsigned(7 downto 0) := (others => '0');
  signal data  : std_ulogic_vector(7 downto 0) := (others => '0');
begin
  lane : for i in 0 to LANES - 1 generate
    signal acc : natural := 0;
  begin
    acc <= acc + 1 when rising_edge(clk) and beat(i) = '1';
  end generate lane;
  count <= count + 1 when rising_edge(clk) and (or beat) = '1';
  data  <= std_ulogic_vector(count) when rising_edge(clk);
  total <= count;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity beat_tb is
end entity beat_tb;

architecture sim of beat_tb is
  signal clk   : std_ulogic := '0';
  signal beat  : std_ulogic_vector(3 downto 0) := "0000";
  signal total : unsigned(7 downto 0);
begin
  clk <= not clk after 5 ns;
  dut : entity work.beat_counter port map (clk => clk, beat => beat, total => total);

  monitor : block is
    alias probe is << signal .beat_tb.dut.count : std_ulogic_vector(7 downto 0) >>;
  begin
    check : process is
    begin
      beat <= "0101";
      wait for 100 ns;
      assert probe = probe report "probe" severity note;
      wait;
    end process check;
  end block monitor;
end architecture sim;
