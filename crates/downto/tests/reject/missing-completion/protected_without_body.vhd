entity txn_counter_tb is
  generic (TXNS : positive := 10);
end entity txn_counter_tb;

architecture sim of txn_counter_tb is
  type counter_t is protected
    procedure increment;
    impure function value return natural;
  end protected counter_t;
  -- counter_t body

  shared variable completed : counter_t;
  signal clk : bit := '0';
  signal done : boolean := false;
begin
  clk <= not clk after 5 ns when not done;

  producer : process is
  begin
    for i in 1 to TXNS loop
      wait until clk = '1';
      completed.increment;
    end loop;
    done <= true;
    wait;
  end process producer;

  checker : process is
  begin
    wait until done;
    assert completed.value = TXNS report "lost transactions" severity failure;
    wait;
  end process checker;
end architecture sim;
