-- Checks the physical-type arithmetic, the predefined attributes on
-- physical types, the tick period measured in simulation and the energy
-- meter's total against a toggle count.
use work.units_pkg.all;

entity units_tb is
  generic (
    CLK_KHZ  : positive := 50_000;
    TICK_KHZ : positive := 1_000;
    WORDS    : positive := 40
  );
end entity units_tb;

architecture sim of units_tb is
  constant CLK_FREQ  : frequency_t := CLK_KHZ * 1 kHz;
  constant TICK_FREQ : frequency_t := TICK_KHZ * 1 kHz;
  constant PERIOD    : time        := period_of(CLK_FREQ);

  signal clk, rst : bit := '0';
  signal tick     : bit;
  signal ticks    : natural;
  signal data     : bit_vector(7 downto 0) := (others => '0');
  signal spent    : energy_t;
  signal toggles  : natural;
  signal done     : boolean := false;
  signal measured : boolean := false;

  function flips (a, b : bit_vector) return natural is
    variable n : natural := 0;
  begin
    for i in a'range loop
      if a(i) /= b(i) then
        n := n + 1;
      end if;
    end loop;
    return n;
  end function flips;
begin
  clk <= not clk after PERIOD / 2 when not done;

  gen : entity work.tick_gen
    generic map (CLK_FREQ => CLK_FREQ, TICK_FREQ => TICK_FREQ)
    port map (clk => clk, rst => rst, tick => tick, ticks => ticks);

  meter : entity work.energy_meter
    generic map (WIDTH => 8, PER_TOGGLE => 100 fJ, WIRE_LENGTH => 3 mm, PER_MM => 20 fJ)
    port map (clk => clk, data => data, spent => spent, toggle => toggles);

  arithmetic : process is
    variable f : frequency_t;
    variable l : length_t;
    variable e : energy_t;
  begin
    -- Unit conversions and mixed-unit arithmetic.
    assert 1 GHz = 1000 MHz and 1 MHz = 1_000_000 Hz severity failure;
    assert 2 m + 50 cm = 2500 mm severity failure;
    assert 1000 mil = 25400 um severity failure;
    assert 3 nJ - 500 pJ = 2500 pJ severity failure;
    assert 1 GHz / 1 MHz = 1000 severity failure;
    assert period_of(100 MHz) = 10 ns and period_of(50 kHz) = 20 us severity failure;
    assert cycles_per(100 MHz, 115_200 Hz) = 868 severity failure;
    assert flight_time(150 mm) = 1000050 fs severity failure;
    assert microwatts(5 nJ, 10 us) = 500 severity failure;
    assert scale(2 nJ, 15) = 300 pJ severity failure;
    assert 5 kHz * 2 = 2 * 5 kHz and 10 kHz / 4 = 2500 Hz severity failure;

    -- Predefined attributes on physical types.
    assert frequency_t'pos(1 kHz) = 1000 severity failure;
    assert frequency_t'val(2_000_000) = 2 MHz severity failure;
    assert length_t'succ(1 mm) = 1000001 nm and length_t'pred(1 um) = 999 nm
      severity failure;
    assert energy_t'low = 0 fJ and energy_t'high = 1E15 fJ severity failure;
    assert audio_rate_t'low = 8 kHz and audio_rate_t'high = 192 kHz severity failure;
    assert audio_rate_t'base'image(5 Hz) = frequency_t'image(5 Hz) severity failure;
    assert frequency_t'low = 0 Hz and frequency_t'right = 1E12 Hz severity failure;
    assert frequency_t'ascending severity failure;
    f := frequency_t'value(frequency_t'image(44_100 Hz));
    assert f = 44100 Hz report "frequency image round trip " & frequency_t'image(f)
      severity failure;
    l := length_t'value("7 mm");
    assert l = 7_000_000 nm report "length'value" severity failure;
    e := energy_t'value(" 12 pJ ");
    assert e = 12000 fJ report "energy'value" severity failure;
    report "images: " & frequency_t'image(3 MHz) & ", " & length_t'image(1 cm) & ", "
      & energy_t'image(1 uJ);
    wait;
  end process arithmetic;

  measure : process is
    variable last_tick : time := 0 ns;
    variable gap       : time;
    variable seen      : natural := 0;
  begin
    rst <= '1';
    wait until clk = '1';
    wait until clk = '1';
    rst <= '0';
    while seen < 5 loop
      wait until tick = '1';
      if seen > 0 then
        gap := now - last_tick;
        assert gap = period_of(TICK_FREQ)
          report "tick gap " & time'image(gap) & ", expected "
            & time'image(period_of(TICK_FREQ))
          severity failure;
      end if;
      last_tick := now;
      seen      := seen + 1;
    end loop;
    assert ticks >= 4 severity failure;
    measured <= true;
    wait;
  end process measure;

  stimulus : process is
    variable word     : natural := 1;
    variable expected : natural := 0;
    variable previous : bit_vector(7 downto 0) := (others => '0');
    variable next_v   : bit_vector(7 downto 0);
  begin
    wait until clk = '0';
    for i in 1 to WORDS loop
      word   := (word * 37 + 11) mod 256;
      for b in 0 to 7 loop
        next_v(b) := '1' when (word / 2 ** b) mod 2 = 1 else '0';
      end loop;
      expected := expected + flips(previous, next_v);
      previous := next_v;
      data     <= next_v;
      wait until clk = '0';
    end loop;
    wait until clk = '0';
    assert toggles = expected
      report "toggles " & integer'image(toggles) & ", expected " & integer'image(expected)
      severity failure;
    assert spent = expected * (100 fJ + 3 * 20 fJ)
      report "energy " & energy_t'image(spent) severity failure;
    report "spent " & integer'image(spent / 1 fJ) & " fJ, "
      & integer'image(microwatts(spent, 1 us)) & " uW over 1 us";
    if not measured then
      wait until measured;
    end if;
    report "phys_units: PASS";
    done <= true;
    wait for PERIOD;
    std.env.finish;
  end process stimulus;
end architecture sim;
