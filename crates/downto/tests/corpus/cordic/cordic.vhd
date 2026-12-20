library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.cordic_pkg.all;

-- Rotation-mode CORDIC producing cosine and sine of a binary-radian angle.
entity cordic is
  generic (
    WIDTH      : positive range 8 to 32 := 16;
    ITERATIONS : positive := 14
  );
  port (
    clk       : in  std_ulogic;
    valid_in  : in  std_ulogic;
    angle     : in  signed(WIDTH - 1 downto 0);
    valid_out : out std_ulogic;
    cosine    : out signed(WIDTH - 1 downto 0);
    sine      : out signed(WIDTH - 1 downto 0)
  );
end entity cordic;

architecture pipelined of cordic is
  constant TABLE : angle_table := atan_table(ITERATIONS, WIDTH);
  constant X0    : integer := scaled_unit(ITERATIONS, WIDTH);
  constant QUARTER : signed(WIDTH - 1 downto 0) := to_signed(2 ** (WIDTH - 2), WIDTH);

  type stage_t is record
    valid : std_ulogic;
    x, y  : signed(WIDTH downto 0);
    z     : signed(WIDTH - 1 downto 0);
  end record stage_t;
  type stage_array is array (0 to ITERATIONS) of stage_t;

  signal pipe : stage_array;
begin
  assert ITERATIONS < WIDTH
    report "more iterations than bits of precision" severity failure;

  -- Fold the angle into the right half plane before iterating.
  prerotate : process (clk) is
    variable quadrant : std_ulogic_vector(1 downto 0);
  begin
    if rising_edge(clk) then
      quadrant := std_ulogic_vector(angle(WIDTH - 1 downto WIDTH - 2));
      pipe(0).valid <= valid_in;
      case quadrant is
        when "01" =>
          pipe(0).x <= (others => '0');
          pipe(0).y <= to_signed(X0, WIDTH + 1);
          pipe(0).z <= angle - QUARTER;
        when "10" =>
          pipe(0).x <= (others => '0');
          pipe(0).y <= to_signed(-X0, WIDTH + 1);
          pipe(0).z <= angle + QUARTER;
        when others =>
          pipe(0).x <= to_signed(X0, WIDTH + 1);
          pipe(0).y <= (others => '0');
          pipe(0).z <= angle;
      end case;
    end if;
  end process prerotate;

  stages : for i in 0 to ITERATIONS - 1 generate
    constant ATAN : signed(WIDTH - 1 downto 0) := to_signed(TABLE(i), WIDTH);
  begin
    rotate : process (clk) is
      alias cur : stage_t is pipe(i);
      alias nxt : stage_t is pipe(i + 1);
    begin
      if rising_edge(clk) then
        nxt.valid <= cur.valid;
        if cur.z(cur.z'high) = '1' then
          nxt.x <= cur.x + shift_right(cur.y, i);
          nxt.y <= cur.y - shift_right(cur.x, i);
          nxt.z <= cur.z + ATAN;
        else
          nxt.x <= cur.x - shift_right(cur.y, i);
          nxt.y <= cur.y + shift_right(cur.x, i);
          nxt.z <= cur.z - ATAN;
        end if;
      end if;
    end process rotate;
  end generate stages;

  valid_out <= pipe(ITERATIONS).valid;
  cosine    <= resize(pipe(ITERATIONS).x, WIDTH);
  sine      <= resize(pipe(ITERATIONS).y, WIDTH);
end architecture pipelined;
