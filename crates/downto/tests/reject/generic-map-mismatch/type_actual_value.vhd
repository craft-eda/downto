entity sample_delay is
  generic (
    type sample_t;
    RESET_VALUE : sample_t;
    TAPS        : positive := 2
  );
  port (
    clk  : in  bit;
    din  : in  sample_t;
    dout : out sample_t
  );
end entity sample_delay;

architecture rtl of sample_delay is
  type taps_t is array (1 to TAPS) of sample_t;
  signal pipe : taps_t := (others => RESET_VALUE);
begin
  step : process (clk) is
  begin
    if clk'event and clk = '1' then
      pipe <= din & pipe(1 to TAPS - 1);
    end if;
  end process step;
  dout <= pipe(TAPS);
end architecture rtl;

entity audio_path is
  port (clk : in bit; left_in : in integer; left_out : out integer);
end entity audio_path;

architecture rtl of audio_path is
begin
  align : entity work.sample_delay
    generic map (sample_t => left_in, RESET_VALUE => 0, TAPS => 3)
    port map (clk => clk, din => left_in, dout => left_out);
end architecture rtl;
