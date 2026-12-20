entity skew_align is
  generic (
    CLK_MHZ  : positive := 200;
    SKEW_NS  : positive := 15
  );
  port (
    clk    : in  bit;
    strobe : in  bit;
    data   : in  bit;
    s_out  : out bit;
    d_out  : out bit
  );
end entity skew_align;

architecture rtl of skew_align is
  constant CYCLE_PS   : positive := 1_000_000 / CLK_MHZ;
  constant SKEW_TAPS  : positive := (SKEW_NS * 1000 + CYCLE_PS - 1) / CYCLE_PS;
begin
  strobe_delay : entity work.delay_line
    generic map (TAPS => SKEW_CYCLES)
    port map (clk => clk, din => strobe, dout => s_out);

  data_delay : entity work.delay_line
    generic map (TAPS => 1)
    port map (clk => clk, din => data, dout => d_out);
end architecture rtl;
