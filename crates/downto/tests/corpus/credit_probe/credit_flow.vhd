library ieee;
use ieee.std_logic_1164.all;

package credit_pkg is
  type credit_ledger is protected
    procedure grant(n : positive);
    procedure spend;
    impure function balance return integer;
    impure function overdrafts return natural;
  end protected credit_ledger;
end package credit_pkg;

package body credit_pkg is
  type credit_ledger is protected body
    variable credits : integer := 0;
    variable over    : natural := 0;

    procedure grant(n : positive) is
    begin
      credits := credits + n;
    end procedure;

    procedure spend is
    begin
      if credits = 0 then
        over := over + 1;
      end if;
      credits := credits - 1;
    end procedure;

    impure function balance return integer is
    begin
      return credits;
    end function;

    impure function overdrafts return natural is
    begin
      return over;
    end function;
  end protected body credit_ledger;
end package body credit_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.credit_pkg.all;

-- Credit-based flow control sender; the ledger is kept for verification.
entity credit_sender is
  generic (INITIAL_CREDITS : positive := 4);
  port (
    clk        : in  std_ulogic;
    rst        : in  std_ulogic;
    credit_ret : in  std_ulogic;
    want_send  : in  std_ulogic;
    send       : out std_ulogic
  );
end entity credit_sender;

architecture rtl of credit_sender is
  shared variable ledger : credit_ledger;
  signal credits : natural range 0 to INITIAL_CREDITS := INITIAL_CREDITS;
  signal fire    : std_ulogic;
begin
  fire <= want_send when credits > 0 else '0';
  send <= fire;

  process (clk) is
    variable c : integer;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        credits <= INITIAL_CREDITS;
        ledger.grant(INITIAL_CREDITS - ledger.balance);
      else
        c := credits;
        if fire = '1' then
          c := c - 1;
          ledger.spend;
        end if;
        if credit_ret = '1' and c < INITIAL_CREDITS then
          c := c + 1;
          ledger.grant(1);
        end if;
        credits <= c;
      end if;
    end if;
  end process;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use work.credit_pkg.all;
use std.env.finish;

entity credit_probe_tb is
  generic (CREDITS : positive := 3);
end entity credit_probe_tb;

architecture sim of credit_probe_tb is
  signal clk        : std_ulogic := '0';
  signal rst        : std_ulogic := '1';
  signal credit_ret : std_ulogic := '0';
  signal want_send  : std_ulogic := '0';
  signal send       : std_ulogic;
  signal running    : boolean := true;
begin
  clk <= not clk after 5 ns when running;

  dut : entity work.credit_sender
    generic map (INITIAL_CREDITS => CREDITS)
    port map (clk, rst, credit_ret, want_send, send);

  -- The consumer returns each credit after a two-cycle round trip.
  credit_ret <= send'delayed(15 ns) when rising_edge(clk);

  process is
    alias ledger is << variable .credit_probe_tb.dut.ledger : credit_ledger >>;
    variable sent : natural := 0;
  begin
    wait until rising_edge(clk);
    rst <= '0';
    want_send <= '1';
    for i in 1 to 40 loop
      wait until rising_edge(clk);
      if send = '1' then
        sent := sent + 1;
      end if;
    end loop;
    assert ledger.overdrafts = 0 report "sender spent credits it did not have" severity failure;
    assert ledger.balance >= 0 and ledger.balance <= CREDITS severity failure;
    assert sent >= 40 / 3 report "throughput below the credit return rate" severity error;
    running <= false;
    wait for 20 ns;
    report "credit_probe: PASS";
    finish;
  end process;
end architecture sim;
