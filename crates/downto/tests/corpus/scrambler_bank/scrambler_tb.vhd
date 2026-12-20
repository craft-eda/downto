-- Scrambles random data on every lane, passes it through a channel that can
-- flip bits and descrambles it with differently seeded receivers. After the
-- receivers synchronise the data must match, and each flipped line bit must
-- cause exactly three output errors.
library ieee;
use ieee.std_logic_1164.all;
use ieee.math_real.all;

library scr_lib;
use scr_lib.scr_pkg.all;

entity scrambler_tb is
  generic (
    LANES  : positive := 4;
    WIDTH  : positive := 16;
    WORDS  : positive := 80;
    ERRORS : natural  := 2);
end entity scrambler_tb;

architecture sim of scrambler_tb is
  constant PERIOD : time     := 10 ns;
  constant BITS   : positive := LANES * WIDTH;
  -- Words until every receiver state holds only received bits.
  constant SYNC   : positive := (MAX_DEGREE + WIDTH - 1) / WIDTH + 1;
  constant ZEROS  : positive := 6;
  -- Word index of the first injected error; later ones follow 12 words apart.
  constant FIRST_ERROR : positive := SYNC + ZEROS + 4;

  subtype bus_t is std_ulogic_vector(BITS - 1 downto 0);
  type history_t is array (0 to 2) of bus_t;

  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal en      : std_ulogic := '0';
  signal tx_in   : bus_t      := (others => '0');
  signal tx_out  : bus_t;
  signal channel : bus_t;
  signal flip    : bus_t      := (others => '0');
  signal rx_out  : bus_t;
  signal done    : boolean    := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  tx : entity scr_lib.scrambler_bank
    generic map (LANES => LANES, WIDTH => WIDTH, RX_MODE => false, SEED_BASE => 5)
    port map (clk => clk, rst => rst, en => en, din => tx_in, dout => tx_out);

  channel <= tx_out xor flip;

  rx : entity scr_lib.scrambler_bank
    generic map (LANES => LANES, WIDTH => WIDTH, RX_MODE => true, SEED_BASE => 1000)
    port map (clk => clk, rst => rst, en => en, din => channel, dout => rx_out);

  stimulus : process is
    variable s1, s2     : positive := 3;
    variable x          : real;
    variable word       : bus_t;
    variable history    : history_t := (others => (others => '0'));
    variable mismatches : natural := 0;
    variable injected   : natural := 0;
    variable lane_ones  : integer_vector(0 to LANES - 1) := (others => 0);
    variable diff       : bus_t;
  begin
    wait until falling_edge(clk);
    wait until falling_edge(clk);
    rst <= '0';
    en  <= '1';
    for n in 0 to WORDS + 1 loop
      if n < ZEROS then
        word := (others => '0');
      else
        for b in word'range loop
          uniform(s1, s2, x);
          word(b) := '1' when x >= 0.5 else '0';
        end loop;
      end if;
      tx_in      <= word;
      history(0) := word;
      wait until falling_edge(clk);

      -- tx_out now holds the scrambled word n; flip one line bit if due.
      flip <= (others => '0');
      if injected < ERRORS and n = FIRST_ERROR + 12 * injected then
        flip((injected mod LANES) * WIDTH + 3) <= '1';
        injected := injected + 1;
      end if;
      -- Scrambled zeros must not stay zero on any lane.
      if n < ZEROS then
        for l in 0 to LANES - 1 loop
          lane_ones(l) := lane_ones(l) + ones(tx_out((l + 1) * WIDTH - 1 downto l * WIDTH));
        end loop;
      elsif n = ZEROS then
        for l in lane_ones'range loop
          assert lane_ones(l) > 0
            report "lane " & natural'image(l) & " sends all zeros" severity failure;
        end loop;
      end if;

      -- rx_out holds the descrambled word n - 1.
      if n >= SYNC + 1 then
        diff := rx_out xor history(1);
        mismatches := mismatches + ones(diff);
        if ones(diff) > 0 then
          report "word " & natural'image(n - 1) & ": " & natural'image(ones(diff))
                 & " bit errors";
        end if;
      end if;
      history(1 to 2) := history(0 to 1);
    end loop;
    assert injected = ERRORS
      report "only " & natural'image(injected) & " errors injected" severity failure;
    assert mismatches = 3 * ERRORS
      report natural'image(mismatches) & " output errors for " & natural'image(ERRORS)
             & " line errors"
      severity failure;
    report "scrambler_bank: PASS";
    done <= true;
    std.env.finish;
  end process stimulus;
end architecture sim;
