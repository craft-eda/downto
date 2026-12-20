library ieee;
use ieee.std_logic_1164.all;

entity event_counter is
  port (
    clk   : in  std_ulogic;
    hit   : in  std_ulogic;
    total : out natural
  );
end entity event_counter;

architecture behav of event_counter is
  type counter_t is protected
    procedure bump;
    impure function value return natural;
  end protected counter_t;

  type counter_t is protected body
    variable n : natural := 0;
    procedure bump is
    begin
      n := n + 1;
    end procedure;
    impure function value return natural is
    begin
      return n;
    end function;
  end protected body counter_t;

  shared variable hits : counter_t;
begin
  tally : process (clk, hits) is
  begin
    if rising_edge(clk) and hit = '1' then
      hits.bump;
    end if;
    total <= hits.value;
  end process tally;
end architecture behav;
