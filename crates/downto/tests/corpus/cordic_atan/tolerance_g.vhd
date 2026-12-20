-- Generic tolerance checker: compares values of any type through a supplied
-- distance function and image function.
package tolerance_g is
  generic (
    type value_t;
    function distance(a, b : value_t) return real;
    function image(v : value_t) return string;
    KIND_NAME : string := "value"
  );
  procedure check(name : string; got, expected : value_t; tolerance : real);
  function within(got, expected : value_t; tolerance : real) return boolean;
end package tolerance_g;

package body tolerance_g is
  function within(got, expected : value_t; tolerance : real) return boolean is
  begin
    return distance(got, expected) <= tolerance;
  end function within;

  procedure check(name : string; got, expected : value_t; tolerance : real) is
  begin
    assert distance(got, expected) <= tolerance
      report KIND_NAME & " " & name & ": got " & image(got) & " expected " & image(expected)
      severity failure;
  end procedure check;
end package body tolerance_g;
