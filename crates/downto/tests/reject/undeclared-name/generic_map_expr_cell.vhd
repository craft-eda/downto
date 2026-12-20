entity delay_line is
  generic (TAPS : positive := 4);
  port (clk, din : in bit; dout : out bit);
end entity delay_line;

architecture rtl of delay_line is
  signal taps_r : bit_vector(1 to TAPS) := (others => '0');
begin
  process (clk) is
  begin
    if clk'event and clk = '1' then
      taps_r <= din & taps_r(1 to TAPS - 1);
    end if;
  end process;
  dout <= taps_r(TAPS);
end architecture rtl;
