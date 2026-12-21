-- Self-checking testbench: a step, an alternating pattern and a pseudo-random
-- sequence pass through the decimator and are compared with the direct FIR.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library cic_lib;
use cic_lib.cic_pkg.all;
use work.cic_ref_pkg.all;

entity cic_tb is
  generic (
    STAGES : positive := 3;
    RATIO  : positive := 8
  );
end entity cic_tb;

architecture sim of cic_tb is
  constant IN_WIDTH : positive := 8;
  constant W        : positive := acc_width(IN_WIDTH, STAGES, RATIO);
  constant SAMPLES  : positive := 24 * RATIO;
  constant PERIOD   : time := 10 ns;

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal in_valid  : std_ulogic := '0';
  signal in_data   : signed(IN_WIDTH - 1 downto 0) := (others => '0');
  signal out_valid : std_ulogic;
  signal out_data  : signed(W - 1 downto 0);
  signal done      : boolean := false;
  signal bank_in    : signed(2 * IN_WIDTH - 1 downto 0);
  signal bank_valid : std_ulogic;
  signal bank_out   : signed(2 * W - 1 downto 0);

  function stimulus return integer_vector is
    variable x    : integer_vector(0 to SAMPLES - 1);
    variable lfsr : unsigned(15 downto 0) := x"ACE1";
  begin
    for n in x'range loop
      lfsr := lfsr(14 downto 0) & (lfsr(15) xor lfsr(13) xor lfsr(12) xor lfsr(10));
      case n / (SAMPLES / 4) is
        when 0      => x(n) := 100;                                 -- step
        when 1      => x(n) := -127 when n mod 2 = 0 else 127;      -- alternating
        when others => x(n) := maximum(-127, to_integer(signed(lfsr(7 downto 0))));
      end case;
    end loop;
    return x;
  end function stimulus;

  constant X : integer_vector(0 to SAMPLES - 1) := stimulus;
  constant H : integer_vector := boxcar_cascade(STAGES, RATIO);
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity cic_lib.cic_decimator
    generic map (IN_WIDTH => IN_WIDTH, STAGES => STAGES, RATIO => RATIO)
    port map (clk => clk, rst => rst, in_valid => in_valid, in_data => in_data,
              out_valid => out_valid, out_data => out_data);

  -- A two-lane bank bound through its configuration: lane 1 sees the
  -- negated input (the stimulus avoids -128), so its output must be the
  -- negated lane 0 output.
  bank_in <= (-in_data) & in_data;

  bank : configuration cic_lib.cic_bank_cfg
    generic map (CHANNELS => 2, IN_WIDTH => IN_WIDTH, STAGES => STAGES, RATIO => RATIO)
    port map (clk => clk, rst => rst, in_valid => in_valid, in_data => bank_in,
              out_valid => bank_valid, out_data => bank_out);

  bank_check : process (clk) is
  begin
    if rising_edge(clk) and bank_valid = '1' then
      assert bank_out(W - 1 downto 0) = out_data
        report "bank lane 0 differs from the single decimator" severity failure;
      assert bank_out(2 * W - 1 downto W) = -out_data
        report "bank lane 1 is not the negated lane 0" severity failure;
    end if;
  end process bank_check;

  drive : process is
  begin
    wait for 3 * PERIOD;
    wait until falling_edge(clk);
    rst <= '0';
    for n in X'range loop
      wait until falling_edge(clk);
      in_data  <= to_signed(X(n), IN_WIDTH);
      in_valid <= '1';
      if n mod 5 = 4 then
        -- An idle cycle: the decimator must hold its state.
        wait until falling_edge(clk);
        in_valid <= '0';
      end if;
    end loop;
    wait until falling_edge(clk);
    in_valid <= '0';
    wait;
  end process drive;

  check : process is
    variable outputs  : natural := 0;
    variable expected : integer;
    variable counts   : stage_count_array := NO_STAGES;
  begin
    assert H'length = STAGES * (RATIO - 1) + 1 report "impulse length" severity failure;
    assert fir_at(H, (0 to H'length - 1 => 1), H'length - 1) = dc_gain(STAGES, RATIO)
      report "reference DC gain" severity failure;
    while outputs < SAMPLES / RATIO loop
      wait until rising_edge(clk) and out_valid = '1';
      expected := fir_at(H, X, outputs * RATIO + RATIO - 1);
      assert to_integer(out_data) = expected
        report "output " & integer'image(outputs) & ": got " & integer'image(to_integer(out_data))
               & " expected " & integer'image(expected)
        severity failure;
      outputs := outputs + 1;
    end loop;
    counts(integrator) := STAGES;
    counts(comb)       := STAGES;
    counts(decimator)  := 1;
    report "structure " & describe(counts);
    report "cic_decimator: PASS";
    done <= true;
    -- The clock stops after its pending edge.
    wait for PERIOD;
    std.env.finish;
  end process check;
end architecture sim;
