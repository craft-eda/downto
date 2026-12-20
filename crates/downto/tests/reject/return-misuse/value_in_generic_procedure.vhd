package sort_pkg is
  procedure swap_if_greater
    generic (type element; function greater(a, b : element) return boolean)
    parameter (variable a, b : inout element);
end package sort_pkg;

package body sort_pkg is
  procedure swap_if_greater
    generic (type element; function greater(a, b : element) return boolean)
    parameter (variable a, b : inout element) is
    variable t : element;
  begin
    if not greater(a, b) then
      return a;
    end if;
    t := a;
    a := b;
    b := t;
  end procedure;
end package body sort_pkg;

entity sorter is
  generic (N : positive := 6);
  port (data : in integer_vector(0 to N - 1); sorted : out integer_vector(0 to N - 1));
end entity sorter;

use work.sort_pkg.all;

architecture behav of sorter is
  procedure swap_int is new swap_if_greater generic map (element => integer, greater => ">");
begin
  bubble : process (data) is
    variable v : integer_vector(0 to N - 1);
  begin
    v := data;
    for i in 0 to N - 2 loop
      for j in 0 to N - 2 - i loop
        swap_int(v(j), v(j + 1));
      end loop;
    end loop;
    sorted <= v;
  end process bubble;
end architecture behav;
