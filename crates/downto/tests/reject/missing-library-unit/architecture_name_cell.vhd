entity edge_detect is
  port (clk, sig : in bit; rise, fall : out bit);
end entity edge_detect;

architecture rtl of edge_detect is
  signal last : bit := '0';
begin
  process (clk) is
  begin
    if clk'event and clk = '1' then
      last <= sig;
    end if;
  end process;
  rise <= sig and not last;
  fall <= last and not sig;
end architecture rtl;
