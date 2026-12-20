library fp_lib;
context fp_lib.fp_ctx;
use fp_lib.fp_util.all;

entity float_mac is
  generic (LATENCY : positive := 2);
  port (
    clk      : in  std_ulogic;
    clear    : in  std_ulogic;
    valid    : in  std_ulogic;
    a, b     : in  \fp-bits\;
    \acc-out\ : out \fp-bits\;
    overflow : out std_ulogic
  );
end entity float_mac;

architecture rtl of float_mac is
  type prod_pipe_t is array (1 to LATENCY) of float32;
  signal products : prod_pipe_t := (others => FP_ZERO);
  signal valids   : std_ulogic_vector(1 to LATENCY) := (others => '0');
  signal acc      : float32 := FP_ZERO;
begin
  multiply : process (clk) is
  begin
    if rising_edge(clk) then
      products(1) <= from_bits(a) * from_bits(b);
      valids(1)   <= valid;
      for s in 2 to LATENCY loop
        products(s) <= products(s - 1);
        valids(s)   <= valids(s - 1);
      end loop;
    end if;
  end process multiply;

  accumulate : process (clk) is
  begin
    if rising_edge(clk) then
      if clear = '1' then
        acc <= FP_ZERO;
      elsif valids(LATENCY) = '1' then
        acc <= acc + products(LATENCY);
      end if;
    end if;
  end process accumulate;

  \acc-out\ <= to_bits(acc);
  overflow  <= '1' when is_special(to_bits(acc)) else '0';
end architecture rtl;
