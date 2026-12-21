-- Checks the recoder against the multiplier value it encodes, then both
-- multipliers against numeric_std: exhaustively for small widths, on corner
-- and pseudo-random operands otherwise.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library arith_lib;
use arith_lib.booth_pkg.all;

entity booth_tb is
  generic (
    WIDTH      : positive := 6;
    EXHAUSTIVE : boolean := true;
    RANDOM     : natural := 200
  );
end entity booth_tb;

architecture sim of booth_tb is
  constant PERIOD : time := 10 ns;
  constant LO     : integer := -2 ** (WIDTH - 1);
  constant HI     : integer := 2 ** (WIDTH - 1) - 1;

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal start    : std_ulogic := '0';
  signal a, b     : signed(WIDTH - 1 downto 0) := (others => '0');
  signal busy     : std_ulogic;
  signal done     : std_ulogic;
  signal p_seq    : signed(2 * WIDTH - 1 downto 0);
  signal p_arr    : signed(2 * WIDTH - 1 downto 0);
  signal finished : boolean := false;

  type pair is record
    x, y : integer;
  end record pair;
  type pair_array is array (natural range <>) of pair;

  function exhaustive_count return natural is
  begin
    if EXHAUSTIVE then
      return (HI - LO + 1) ** 2;
    end if;
    return 0;
  end function exhaustive_count;

  impure function operands return pair_array is
    constant CORNERS : integer_vector := (LO, LO + 1, -2, -1, 0, 1, 2, HI - 1, HI);
    variable count   : natural;
    variable r       : pair_array(0 to exhaustive_count + CORNERS'length ** 2 + RANDOM - 1);
    variable k       : natural := 0;
    variable seed    : natural := 12345;
  begin
    if EXHAUSTIVE then
      for x in LO to HI loop
        for y in LO to HI loop
          r(k) := (x, y);
          k := k + 1;
        end loop;
      end loop;
    end if;
    for i in CORNERS'range loop
      for j in CORNERS'range loop
        r(k) := (x => CORNERS(i), y => CORNERS(j));
        k := k + 1;
      end loop;
    end loop;
    for i in 1 to RANDOM loop
      seed := (seed * 75 + 74) mod 65537;
      r(k).x := LO + seed mod (HI - LO + 1);
      seed := (seed * 75 + 74) mod 65537;
      r(k).y := LO + seed mod (HI - LO + 1);
      k := k + 1;
    end loop;
    return r(0 to k - 1);
  end function operands;
begin
  clk <= not clk after PERIOD / 2 when not finished;

  seq : entity arith_lib.booth_seq
    generic map (WIDTH => WIDTH)
    port map (clk, rst, start, a, b, busy, done, p_seq);

  arr : entity arith_lib.booth_array
    generic map (WIDTH => WIDTH)
    port map (clk => clk, a => a, b => b, product => p_arr);

  recoder_check : process is
    variable d   : digit_array(0 to (WIDTH + 1) / 2 - 1);
    variable sum : integer;
  begin
    for v in LO to HI loop
      next when not EXHAUSTIVE and v mod 97 /= 0;
      d := recode(to_signed(v, WIDTH));
      sum := 0;
      for i in d'reverse_range loop
        sum := sum * 4 + d(i);
      end loop;
      assert sum = v
        report "recode " & integer'image(v) & " -> " & digits_image(d) severity failure;
    end loop;
    report "recoding verified; 45 recodes as " & digits_image(recode(to_signed(45, 8)));
    wait;
  end process recoder_check;

  drive : process is
    constant OPS : pair_array := operands;
    variable want : signed(2 * WIDTH - 1 downto 0);
  begin
    report integer'image(OPS'length) & " operand pairs";
    wait until falling_edge(clk);
    rst <= '0';
    for i in OPS'range loop
      a     <= to_signed(OPS(i).x, WIDTH);
      b     <= to_signed(OPS(i).y, WIDTH);
      start <= '1';
      wait until falling_edge(clk);
      start <= '0';
      want  := to_signed(OPS(i).x, WIDTH) * to_signed(OPS(i).y, WIDTH);
      assert p_arr = want
        report "array " & integer'image(OPS(i).x) & " * " & integer'image(OPS(i).y) & " = "
               & integer'image(to_integer(p_arr))
        severity failure;
      wait until done = '1' for 50 * PERIOD;
      assert done = '1' report "sequential multiplier timed out" severity failure;
      assert p_seq = want
        report "sequential " & integer'image(OPS(i).x) & " * " & integer'image(OPS(i).y) & " = "
               & integer'image(to_integer(p_seq))
        severity failure;
      wait until falling_edge(clk);
    end loop;
    report "booth_multiplier: PASS";
    finished <= true;
    -- The clock stops after its pending edge.
    wait for PERIOD;
    std.env.finish;
  end process drive;
end architecture sim;
