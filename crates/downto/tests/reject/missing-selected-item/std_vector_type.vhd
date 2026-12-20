entity histogram is
  generic (BINS : positive := 8; MAX_VALUE : positive := 255);
  port (
    clk    : in  bit;
    sample : in  natural range 0 to MAX_VALUE;
    valid  : in  bit;
    clear  : in  bit;
    peak   : out natural range 0 to BINS - 1
  );
end entity histogram;

architecture rtl of histogram is
  constant BIN_WIDTH : positive := (MAX_VALUE + BINS) / BINS;
  signal counts : std.standard.natural_vector(0 to BINS - 1) := (others => 0);
begin
  tally : process (clk) is
    variable best : natural range 0 to BINS - 1;
  begin
    if clk'event and clk = '1' then
      if clear = '1' then
        counts <= (others => 0);
      elsif valid = '1' then
        counts(sample / BIN_WIDTH) <= counts(sample / BIN_WIDTH) + 1;
      end if;
      best := 0;
      for b in counts'range loop
        if counts(b) > counts(best) then
          best := b;
        end if;
      end loop;
      peak <= best;
    end if;
  end process tally;
end architecture rtl;
