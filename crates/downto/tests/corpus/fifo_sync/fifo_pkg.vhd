package fifo_pkg is
  type read_mode_t is (STANDARD, FWFT, REGISTERED);

  function clog2(n : positive) return natural;
  function threshold(depth : positive; percent : natural range 0 to 100) return natural;
end package fifo_pkg;

package body fifo_pkg is
  function clog2(n : positive) return natural is
    variable bits  : natural := 0;
    variable value : natural := 1;
  begin
    while value < n loop
      value := value * 2;
      bits  := bits + 1;
    end loop;
    return bits;
  end function;

  function threshold(depth : positive; percent : natural range 0 to 100) return natural is
  begin
    return depth * percent / 100;
  end function;
end package body fifo_pkg;
