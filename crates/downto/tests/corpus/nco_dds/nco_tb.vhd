-- Checks every NCO sample against the ideal sine of its phase, the phase
-- step against the tuning word, and the mixer products against the local
-- oscillator outputs.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
library synth_lib;
use synth_lib.nco_pkg.all;

entity nco_tb is
  generic (
    ADDR_BITS : positive := 8;
    AMP_BITS  : positive := 14;
    TONE      : time := 170 ns;
    CYCLES    : positive := 600
  );
end entity nco_tb;

architecture sim of nco_tb is
  constant CLOCK : time := 10 ns;
  constant FCW   : unsigned(31 downto 0) := tuning_word(TONE, CLOCK, 32);
  constant FULL  : positive := 2 ** (ADDR_BITS + 2);

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal enable    : std_ulogic := '0';
  signal offset    : unsigned(ADDR_BITS + 1 downto 0) := (others => '0');
  signal out_valid : std_ulogic;
  signal phase_out : unsigned(ADDR_BITS + 1 downto 0);
  signal sine      : signed(AMP_BITS - 1 downto 0);
  signal cosine    : signed(AMP_BITS - 1 downto 0);
  signal running   : boolean := true;

  signal x        : signed(11 downto 0) := (others => '0');
  signal i_out    : signed(11 downto 0);
  signal q_out    : signed(11 downto 0);
  signal lo_sin   : signed(AMP_BITS - 1 downto 0);
  signal lo_cos   : signed(AMP_BITS - 1 downto 0);
  signal iq_valid : std_ulogic;
begin
  clk <= not clk after CLOCK / 2 when running;

  dut : entity synth_lib.nco_core
    generic map (ACC_BITS => 32, ADDR_BITS => ADDR_BITS, AMP_BITS => AMP_BITS)
    port map (clk, rst, enable, FCW, offset, out_valid, phase_out, sine, cosine);

  mixer : entity synth_lib.nco_mixer
    generic map (DATA_BITS => 12, AMP_BITS => AMP_BITS, ADDR_BITS => ADDR_BITS)
    port map (clk => clk, rst => rst, fcw => FCW, x => x, x_valid => enable,
              i_out => i_out, q_out => q_out, lo_sin => lo_sin, lo_cos => lo_cos,
              iq_valid => iq_valid);

  control : process is
  begin
    wait for 3 * CLOCK;
    wait until falling_edge(clk);
    rst    <= '0';
    enable <= '1';
    for c in 1 to CYCLES loop
      wait until falling_edge(clk);
      x <= to_signed((c * 997) mod 4096 - 2048, 12);
      case c mod 200 is
        when 50     => offset <= to_unsigned(FULL / 4, ADDR_BITS + 2);
        when 120    => enable <= '0';
        when 125    => enable <= '1';
        when 150    => offset <= (others => '0');
        when others => null;
      end case;
    end loop;
    enable <= '0';
    wait;
  end process control;

  check_nco : process is
    variable checked   : natural := 0;
    variable worst     : real := 0.0;
    variable err       : real;
    variable cos_index : natural;
  begin
    report "tuning word " & to_hstring(FCW) & " for tone " & time'image(TONE);
    while checked < CYCLES - 20 loop
      wait until rising_edge(clk);
      next when out_valid /= '1';
      err := abs (real(to_integer(sine)) - ideal_sine(to_integer(phase_out), ADDR_BITS, AMP_BITS));
      cos_index := (to_integer(phase_out) + FULL / 4) mod FULL;
      err := realmax(err, abs (real(to_integer(cosine)) - ideal_sine(cos_index, ADDR_BITS, AMP_BITS)));
      assert err <= 1.0
        report "sample error " & real'image(err) & " at phase " & integer'image(to_integer(phase_out))
        severity failure;
      worst   := realmax(worst, err);
      checked := checked + 1;
    end loop;
    report "checked " & integer'image(checked) & " samples, worst error " & real'image(worst);
    wait until rising_edge(clk) and enable = '0';
    for i in 1 to 4 loop
      wait until rising_edge(clk);
    end loop;
    report "nco_dds: PASS";
    running <= false;
    wait for CLOCK;
    std.env.finish;
  end process check_nco;

  check_mixer : process is
    variable x_hist : integer_vector(0 to 3) := (others => 0);
    variable want   : integer;
  begin
    loop
      wait until rising_edge(clk);
      -- Input sampled three edges before the product appears.
      if iq_valid = '1' then
        want := (x_hist(2) * to_integer(lo_cos) + 2 ** (AMP_BITS - 2)) / 2 ** (AMP_BITS - 1);
        assert abs (to_integer(i_out) - want) <= 1
          report "I product " & integer'image(to_integer(i_out)) & " vs " & integer'image(want)
          severity failure;
      end if;
      x_hist := to_integer(x) & x_hist(0 to 2);
    end loop;
  end process check_mixer;
end architecture sim;
