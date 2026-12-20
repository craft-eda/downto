package checksum_pkg is
  type byte_array is array (natural range <>) of natural range 0 to 255;
  procedure fletcher(data : in byte_array; sum1, sum2 : out natural);
end package checksum_pkg;

package body checksum_pkg is
  procedure accumulate(weight : in natural; total : inout natural) is
  begin
    weight := total + weight;
    total := total mod 255;
  end procedure;

  procedure fletcher(data : in byte_array; sum1, sum2 : out natural) is
    variable a, b : natural := 0;
  begin
    for i in data'range loop
      accumulate(data(i), a);
      accumulate(a, b);
    end loop;
    sum1 := a;
    sum2 := b;
  end procedure;
end package body checksum_pkg;
