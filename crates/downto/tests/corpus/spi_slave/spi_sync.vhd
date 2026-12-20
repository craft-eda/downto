-- Two-stage synchronisers for the SPI pins and edge pulses in the system
-- clock domain.
library ieee;
use ieee.std_logic_1164.all;

entity spi_sync is
  generic (
    STAGES : positive range 2 to 4 := 2
  );
  port (
    clk        : in  std_ulogic;
    sclk       : in  std_ulogic;
    cs_n       : in  std_ulogic;
    mosi       : in  std_ulogic;
    sclk_rise  : out std_ulogic;
    sclk_fall  : out std_ulogic;
    cs_active  : out std_ulogic;
    cs_start   : out std_ulogic;
    mosi_s     : out std_ulogic
  );
end entity spi_sync;

architecture rtl of spi_sync is
  type pipe_t is array (1 to STAGES + 1) of std_ulogic_vector(2 downto 0);
  signal pipe : pipe_t := (others => "010");
  alias sclk_now  : std_ulogic is pipe(STAGES)(0);
  alias sclk_prev : std_ulogic is pipe(STAGES + 1)(0);
  alias cs_now    : std_ulogic is pipe(STAGES)(1);
  alias cs_prev   : std_ulogic is pipe(STAGES + 1)(1);
begin
  shift : process (clk) is
  begin
    if rising_edge(clk) then
      pipe <= std_ulogic_vector'(mosi, cs_n, sclk) & pipe(1 to STAGES);
    end if;
  end process shift;

  sclk_rise <= sclk_now and not sclk_prev;
  sclk_fall <= sclk_prev and not sclk_now;
  cs_active <= not cs_now;
  cs_start  <= cs_prev and not cs_now;
  mosi_s    <= pipe(STAGES)(2);
end architecture rtl;
