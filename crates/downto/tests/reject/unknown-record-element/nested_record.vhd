package ddr_timing is
  type cycles_t is record
    setup_ns : natural;
    hold_ns  : natural;
  end record;
  type device_t is record
    name   : string(1 to 8);
    timing : cycles_t;
    banks  : positive;
  end record;
  constant PART : device_t := ("MT41K256", (setup_ns => 14, hold_ns => 6), 8);
end package ddr_timing;

use work.ddr_timing.all;

entity ddr_ctrl is
  generic (CLOCK_NS : positive := 3);
end entity ddr_ctrl;

architecture rtl of ddr_ctrl is
  function cycles(ns, period : positive) return natural is
  begin
    return (ns + period - 1) / period;
  end function;

  constant SETUP_CYCLES : natural := cycles(PART.timing.setup, CLOCK_NS);
  constant HOLD_CYCLES  : natural := cycles(PART.timing.hold_ns, CLOCK_NS);
begin
  assert SETUP_CYCLES + HOLD_CYCLES < 16 severity failure;
end architecture rtl;
