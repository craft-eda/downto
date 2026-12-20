library fp_lib;
context fp_lib.fp_ctx;
use fp_lib.fp_util.all;
use std.env.all;

entity float_mac_tb is
  generic (
    LATENCY : positive := 2;
    TERMS   : positive := 8
  );
end entity float_mac_tb;

architecture sim of float_mac_tb is
  type real_vector_t is array (natural range <>) of real;

  function ramp(n : positive; start, step : real) return real_vector_t is
    variable v : real_vector_t(0 to n - 1);
  begin
    for i in v'range loop
      v(i) := start + step * real(i);
    end loop;
    return v;
  end function;

  constant XS : real_vector_t := ramp(TERMS, 0.5, 0.25);
  constant YS : real_vector_t := ramp(TERMS, -1.0, 0.125);

  function dot(x, y : real_vector_t) return real is
    variable s : real := 0.0;
  begin
    for i in x'range loop
      s := s + x(i) * y(i);
    end loop;
    return s;
  end function;

  constant EXPECTED : real := dot(XS, YS);

  signal clk       : std_ulogic := '0';
  signal clear     : std_ulogic := '1';
  signal valid     : std_ulogic := '0';
  signal a, b, acc : \fp-bits\ := (others => '0');
  signal overflow  : std_ulogic;
  signal count     : unsigned(15 downto 0) := 16D"1000";
  signal as_float  : \fp-bits\;
begin
  assert to_bits(FP_ONE) = 32X"3F80_0000" report "FP_ONE encoding" severity failure;

  clk <= not clk after 5 ns;

  dut : entity work.float_mac
    generic map (LATENCY => LATENCY)
    port map (clk => clk, clear => clear, valid => valid, a => a, b => b,
              \acc-out\ => acc, overflow => overflow);

  conv : entity work.int_to_float
    generic map (WIDTH => 16)
    port map (value => count, result => as_float);

  stimulus : process is
    variable got : real;
  begin
    assert is_special(\FP-INF\) and is_special(CANON_NAN) severity failure;
    wait until rising_edge(clk);
    clear <= '0';
    for i in XS'range loop
      a     <= to_bits(to_float(XS(i), float32'high, -float32'low));
      b     <= to_bits(to_float(YS(i), float32'high, -float32'low));
      valid <= '1';
      wait until rising_edge(clk);
    end loop;
    valid <= '0';
    for i in 0 to LATENCY + 1 loop
      wait until rising_edge(clk);
    end loop;
    got := to_real(from_bits(acc));
    assert abs (got - EXPECTED) < 1.0e-4
      report "dot product " & real'image(got) & " expected " & real'image(EXPECTED)
      severity error;
    assert overflow = '0' severity error;
    assert ulp_distance(as_float, to_bits(to_float(1000.0, float32'high, -float32'low))) = 0
      report "int_to_float mismatch" severity error;
    finish;
  end process stimulus;
end architecture sim;
