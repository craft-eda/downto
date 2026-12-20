-- Feeds random words to every lane and compares each output, delayed by
-- the configured number of stages, with the reference function.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

library gen_lib;
use gen_lib.lane_pkg.all;

entity lane_array_tb is
  generic (
    LANES  : positive := 6;
    WIDTH  : positive := 8;
    STAGES : natural  := 1;
    WORDS  : positive := 64);
end entity lane_array_tb;

architecture sim of lane_array_tb is
  constant PERIOD : time          := 10 ns;
  constant KINDS  : kind_vector_t := default_kinds(LANES);

  subtype word_t is std_ulogic_vector(WIDTH - 1 downto 0);
  subtype lanes_t is word_array_t(0 to LANES - 1)(WIDTH - 1 downto 0);

  -- Iterations between applying a word and seeing it: the check waits for
  -- one clock edge already.
  constant DELAY : natural := maximum(STAGES, 1) - 1;

  type history_t is array (0 to DELAY) of lanes_t;

  signal clk  : std_ulogic := '0';
  signal din  : lanes_t    := (others => (others => '0'));
  signal dout : lanes_t;
  signal done : boolean    := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity gen_lib.lane_array
    generic map (LANES => LANES, WIDTH => WIDTH, STAGES => STAGES, KINDS => KINDS)
    port map (clk => clk, din => din, dout => dout);

  stimulus : process is
    variable s1, s2   : positive := 7;
    variable r        : real;
    variable history  : history_t := (others => (others => (others => '0')));
    variable w        : word_t;
    variable expected : word_t;
    variable checks   : natural := 0;
  begin
    for n in 0 to WORDS + DELAY loop
      -- Apply a new set of words just after the falling edge.
      wait until falling_edge(clk);
      for i in 0 to LANES - 1 loop
        if n = 0 then
          w := (others => '1');
        elsif n = 1 then
          w := (others => '0');
        else
          for b in w'range loop
            uniform(s1, s2, r);
            w(b) := '1' when r > 0.5 else '0';
          end loop;
        end if;
        history(0)(i) := w;
      end loop;
      din <= history(0);
      -- Check just after the next rising edge, once the registers have taken it.
      if STAGES = 0 then
        wait for 1 ns;
      else
        wait until rising_edge(clk);
        wait for 1 ns;
      end if;
      if n >= DELAY then
        for i in 0 to LANES - 1 loop
          expected := lane_reference(KINDS(i), history(DELAY)(i));
          assert dout(i) = expected
            report "word " & natural'image(n) & " lane " & natural'image(i) & " ("
                   & lane_kind_t'image(KINDS(i)) & "): " & to_string(dout(i))
                   & ", expected " & to_string(expected)
            severity failure;
          checks := checks + 1;
        end loop;
      end if;
      history(1 to DELAY) := history(0 to DELAY - 1);
    end loop;
    assert checks = (WORDS + 1) * LANES
      report "checked " & natural'image(checks) severity failure;
    report "generate_nest: PASS";
    done <= true;
    std.env.finish;
  end process stimulus;
end architecture sim;
