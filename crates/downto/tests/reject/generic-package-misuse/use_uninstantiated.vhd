package ring_math is
  generic (SIZE : positive);
  function wrap_inc(i : natural) return natural;
end package ring_math;

package body ring_math is
  function wrap_inc(i : natural) return natural is
  begin
    return (i + 1) mod SIZE;
  end function;
end package body ring_math;

package ring8 is new work.ring_math generic map (SIZE => 8);

use work.ring_math.all;

entity ring_pointer is
  port (clk : in bit; advance : in bit; ptr : out natural);
end entity ring_pointer;

architecture rtl of ring_pointer is
  signal p : natural := 0;
begin
  step : process (clk) is
  begin
    if clk'event and clk = '1' and advance = '1' then
      p <= wrap_inc(p);
    end if;
  end process step;
  ptr <= p;
end architecture rtl;
