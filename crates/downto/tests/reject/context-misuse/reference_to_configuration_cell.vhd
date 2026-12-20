entity blink is
  generic (HALF : positive := 4);
  port (clk : in bit; led : out bit);
end entity blink;

architecture rtl of blink is
  signal n : natural range 0 to HALF - 1 := 0;
  signal s : bit := '0';
begin
  process (clk) is
  begin
    if clk'event and clk = '1' then
      if n = HALF - 1 then
        n <= 0;
        s <= not s;
      else
        n <= n + 1;
      end if;
    end if;
  end process;
  led <= s;
end architecture rtl;

configuration blink_cfg of blink is
  for rtl
  end for;
end configuration blink_cfg;
