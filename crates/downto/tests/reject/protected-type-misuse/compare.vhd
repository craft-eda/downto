package seq_pkg is
  type sequence_counter is protected
    procedure advance;
    impure function value return natural;
  end protected sequence_counter;
end package seq_pkg;

package body seq_pkg is
  type sequence_counter is protected body
    variable n : natural := 0;
    procedure advance is
    begin
      n := n + 1;
    end procedure;
    impure function value return natural is
    begin
      return n;
    end function;
  end protected body sequence_counter;
end package body seq_pkg;

use work.seq_pkg.all;

entity seq_checker is
end entity seq_checker;

architecture sim of seq_checker is
  shared variable tx_seq, rx_seq : sequence_counter;
begin
  compare : process is
  begin
    for i in 1 to 5 loop
      tx_seq.advance;
      rx_seq.advance;
    end loop;
    assert tx_seq = rx_seq report "sequence drift" severity error;
    wait;
  end process compare;
end architecture sim;
