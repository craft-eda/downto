library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library soc_lib;
use soc_lib.periph_pkg.all;

entity gpio is
  generic (N_PINS : positive := 8);
  port (
    clk, rst : in  std_ulogic;
    sel, we  : in  std_ulogic;
    wdata    : in  word_t;
    rdata    : out word_t;
    pins     : out std_ulogic_vector(N_PINS - 1 downto 0)
  );
begin
  assert N_PINS <= word_t'length report "gpio wider than the bus" severity failure;
end entity gpio;

architecture rtl of gpio is
  signal outputs : std_ulogic_vector(N_PINS - 1 downto 0);
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        outputs <= (others => '0');
      elsif (sel and we) = '1' then
        outputs <= wdata(N_PINS - 1 downto 0);
      end if;
    end if;
  end process;
  pins  <= outputs;
  rdata <= std_ulogic_vector(resize(unsigned(outputs), word_t'length));
end architecture rtl;

-- Transparent-latch variant used by low-power builds.
architecture latched of gpio is
  signal outputs : std_ulogic_vector(N_PINS - 1 downto 0) := (others => '0');
begin
  outputs <= wdata(N_PINS - 1 downto 0) when (sel and we and not clk) = '1';
  pins    <= outputs;
  rdata   <= (31 downto N_PINS => '0') & outputs;
end architecture latched;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library soc_lib;
use soc_lib.periph_pkg.all;

entity timer is
  generic (WIDTH : positive range 1 to 32 := 32);
  port (
    clk, rst : in  std_ulogic;
    sel, we  : in  std_ulogic;
    wdata    : in  word_t;
    rdata    : out word_t;
    expired  : out std_ulogic
  );
end entity timer;

architecture rtl of timer is
  signal count  : unsigned(WIDTH - 1 downto 0);
  signal reload : unsigned(WIDTH - 1 downto 0);
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      expired <= '0';
      if rst = '1' then
        count  <= (others => '0');
        reload <= (others => '1');
      elsif (sel and we) = '1' then
        reload <= unsigned(wdata(WIDTH - 1 downto 0));
        count  <= unsigned(wdata(WIDTH - 1 downto 0));
      elsif count = 0 then
        count   <= reload;
        expired <= '1';
      else
        count <= count - 1;
      end if;
    end if;
  end process;
  rdata <= std_ulogic_vector(resize(count, word_t'length));
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
library soc_lib;
use soc_lib.periph_pkg.all;

entity bus_monitor is
  port (
    clk   : in std_ulogic;
    sel   : in std_ulogic_vector;
    we    : in std_ulogic
  );
end entity bus_monitor;

architecture rtl of bus_monitor is
begin
  check : process (clk) is
    variable hits : natural;
  begin
    if rising_edge(clk) then
      hits := 0;
      for i in sel'range loop
        if sel(i) = '1' then
          hits := hits + 1;
        end if;
      end loop;
      assert hits <= 1 report "multiple slots selected" severity error;
    end if;
  end process check;
end architecture rtl;
