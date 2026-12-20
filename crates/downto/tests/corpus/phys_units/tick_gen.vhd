-- A tick generator whose divisor is computed from physical frequencies,
-- and an energy meter that accumulates a per-toggle energy for a bus.
use work.units_pkg.all;

entity tick_gen is
  generic (
    CLK_FREQ  : frequency_t := 50 MHz;
    TICK_FREQ : frequency_t := 1 MHz
  );
  port (
    clk   : in  bit;
    rst   : in  bit;
    tick  : out bit;
    ticks : out natural
  );
end entity tick_gen;

architecture rtl of tick_gen is
  constant DIVISOR : positive := cycles_per(CLK_FREQ, TICK_FREQ);
  signal counter   : natural range 0 to DIVISOR - 1 := 0;
  signal total     : natural := 0;
begin
  assert DIVISOR >= 2
    report "tick_gen: tick frequency " & frequency_t'image(TICK_FREQ)
      & " too close to the clock " & frequency_t'image(CLK_FREQ)
    severity failure;

  count : process (clk) is
  begin
    if clk'event and clk = '1' then
      tick <= '0';
      if rst = '1' then
        counter <= 0;
        total   <= 0;
      elsif counter = DIVISOR - 1 then
        counter <= 0;
        tick    <= '1';
        total   <= total + 1;
      else
        counter <= counter + 1;
      end if;
    end if;
  end process count;

  ticks <= total;
end architecture rtl;

use work.units_pkg.all;

entity energy_meter is
  generic (
    WIDTH       : positive := 8;
    PER_TOGGLE  : energy_t := 120 fJ;
    -- Extra energy per toggle for each millimetre of wire.
    WIRE_LENGTH : length_t := 2 mm;
    PER_MM      : energy_t := 35 fJ
  );
  port (
    clk    : in  bit;
    data   : in  bit_vector(WIDTH - 1 downto 0);
    spent  : out energy_t := 0 fJ;
    toggle : out natural  := 0
  );
end entity energy_meter;

architecture behaviour of energy_meter is
  constant PER_BIT : energy_t := PER_TOGGLE + PER_MM * (WIRE_LENGTH / 1 mm);
begin
  meter : process (clk) is
    variable previous : bit_vector(WIDTH - 1 downto 0) := (others => '0');
    variable flips    : natural;
    variable sum      : energy_t := 0 fJ;
    variable count    : natural  := 0;
  begin
    if clk'event and clk = '1' then
      flips := 0;
      for i in data'range loop
        if data(i) /= previous(i) then
          flips := flips + 1;
        end if;
      end loop;
      previous := data;
      sum      := sum + flips * PER_BIT;
      count    := count + flips;
      spent    <= sum;
      toggle   <= count;
    end if;
  end process meter;
end architecture behaviour;
