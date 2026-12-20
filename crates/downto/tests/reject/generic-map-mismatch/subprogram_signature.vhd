entity max_tracker is
  generic (
    type item_t;
    function better(a, b : item_t) return boolean
  );
  port (
    clk  : in  bit;
    item : in  item_t;
    best : out item_t
  );
end entity max_tracker;

architecture rtl of max_tracker is
begin
  track : process (clk) is
    variable current : item_t := item;
  begin
    if clk'event and clk = '1' then
      if better(item, current) then
        current := item;
      end if;
      best <= current;
    end if;
  end process track;
end architecture rtl;

entity peak_hold is
  port (clk : in bit; level : in natural; peak : out natural);
end entity peak_hold;

architecture rtl of peak_hold is
  function larger(a, b : natural) return natural is
  begin
    return maximum(a, b);
  end function;
  function above(a, b : natural) return boolean is
  begin
    return a > b;
  end function;
begin
  hold : entity work.max_tracker
    generic map (item_t => natural, better => larger)
    port map (clk => clk, item => level, best => peak);
end architecture rtl;
