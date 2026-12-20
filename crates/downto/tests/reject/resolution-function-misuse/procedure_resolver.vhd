package acc_pkg is
  type sample_array is array (natural range <>) of integer;
  procedure accumulate(samples : sample_array; total : out integer);
  function sum_all(samples : sample_array) return integer;
  subtype summed is accumulate integer;
end package acc_pkg;

package body acc_pkg is
  procedure accumulate(samples : sample_array; total : out integer) is
    variable t : integer := 0;
  begin
    for i in samples'range loop
      t := t + samples(i);
    end loop;
    total := t;
  end procedure;

  function sum_all(samples : sample_array) return integer is
    variable t : integer;
  begin
    accumulate(samples, t);
    return t;
  end function;
end package body acc_pkg;

use work.acc_pkg.all;

entity current_sum is
  port (rail_a, rail_b : in integer; total : out integer);
end entity current_sum;

architecture model of current_sum is
  signal node : summed;
begin
  node <= rail_a;
  node <= rail_b;
  total <= node;
end architecture model;
