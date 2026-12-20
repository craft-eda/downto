package dsp_steps is
  type gain_t is range 0.0 to 8.0;
  function next_gain(g : gain_t) return gain_t;
end package dsp_steps;

package body dsp_steps is
  function next_gain(g : gain_t) return gain_t is
  begin
    if g < gain_t'high then
      return gain_t'succ(g);
    end if;
    return g;
  end function;
end package body dsp_steps;

use work.dsp_steps.all;

entity agc_step is
  generic (START : real := 1.0);
end entity agc_step;

architecture rtl of agc_step is
  constant G1 : gain_t := next_gain(gain_t(START));
begin
  assert G1 > gain_t(START) severity failure;
end architecture rtl;

-- The automatic gain control walks the gain upward one step per frame.
