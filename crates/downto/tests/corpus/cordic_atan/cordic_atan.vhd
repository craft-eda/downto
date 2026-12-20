-- Pipelined vectoring CORDIC: magnitude (scaled by the CORDIC gain) and
-- angle of the input vector, one result per clock after ITERATIONS + 1 cycles.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library cordic_lib;
use cordic_lib.cordic_atan_pkg.all;

entity cordic_atan is
  generic (
    WIDTH      : positive range 8 to 28 := 16;
    ITERATIONS : positive := 14
  );
  port (
    clk       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    x_in      : in  signed(WIDTH - 1 downto 0);
    y_in      : in  signed(WIDTH - 1 downto 0);
    out_valid : out std_ulogic;
    magnitude : out unsigned(WIDTH + 1 downto 0);
    angle     : out signed(WIDTH - 1 downto 0)
  );
end entity cordic_atan;

architecture pipelined of cordic_atan is
  constant ALPHA : angle_table(0 to ITERATIONS - 1) := atan_table(ITERATIONS, WIDTH);
  signal pipe : stage_array(0 to ITERATIONS) := (others => IDLE_STAGE);
begin
  -- Quadrant pre-rotation into the right half plane.
  prerotate : process (clk) is
    variable s : stage_t;
  begin
    if rising_edge(clk) then
      s := IDLE_STAGE;
      s.valid := in_valid;
      if x_in(x_in'left) = '0' then
        s.x := resize(x_in, 32);
        s.y := resize(y_in, 32);
      elsif y_in(y_in'left) = '0' then
        s.x := resize(y_in, 32);
        s.y := -resize(x_in, 32);
        s.z := to_signed(quarter_turn(WIDTH), 32);
      else
        s.x := -resize(y_in, 32);
        s.y := resize(x_in, 32);
        s.z := to_signed(-quarter_turn(WIDTH), 32);
      end if;
      pipe(0) <= s;
    end if;
  end process prerotate;

  stages : for i in 0 to ITERATIONS - 1 generate
    step : process (clk) is
      variable s : stage_t;
    begin
      if rising_edge(clk) then
        s := pipe(i);
        micro_rotate(s, i, ALPHA(i));
        pipe(i + 1) <= s;
      end if;
    end process step;
  end generate stages;

  out_valid <= pipe(ITERATIONS).valid;
  magnitude <= unsigned(pipe(ITERATIONS).x(WIDTH + 1 downto 0));
  angle     <= pipe(ITERATIONS).z(WIDTH - 1 downto 0);
end architecture pipelined;
