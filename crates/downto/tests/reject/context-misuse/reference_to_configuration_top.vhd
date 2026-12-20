context work.blink_cfg;

entity status_leds is
  port (
    clk   : in  bit;
    heart : out bit;
    alarm : out bit;
    fault : in  bit
  );
end entity status_leds;

architecture rtl of status_leds is
  signal slow : bit;
begin
  heartbeat : configuration work.blink_cfg
    generic map (HALF => 8)
    port map (clk => clk, led => slow);

  heart <= slow;
  alarm <= fault and slow;

  assert true report "status LEDs ready" severity note;
end architecture rtl;
