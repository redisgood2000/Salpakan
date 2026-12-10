package Salpakan::AI;
use strict;
use warnings;
use Exporter 'import';
use Scalar::Util qw(looks_like_number);
our @EXPORT_OK = qw(choose_move);

sub _finite_number {
    my ($value, $field) = @_;
    die "$field must be a finite number"
        if !defined($value) || ref($value) || !looks_like_number($value)
        || $value != $value || abs($value) >= 1e100;
    return 0 + $value;
}

sub _validate_coordinate {
    my ($coordinate, $name) = @_;
    die "$name must be a two-element coordinate" unless ref($coordinate) eq 'ARRAY' && @$coordinate == 2;
    my $row = _finite_number($coordinate->[0], "$name row");
    my $column = _finite_number($coordinate->[1], "$name column");
    die "$name row is outside the 8-row board" unless $row == int($row) && $row >= 0 && $row <= 7;
    die "$name column is outside the 9-column board" unless $column == int($column) && $column >= 0 && $column <= 8;
}

sub choose_move {
    my ($request) = @_;
    die "request must be a hash" unless ref($request) eq 'HASH';
    die "unsupported protocol_version" unless ($request->{protocol_version} // 0) == 1;
    my $difficulty = $request->{difficulty} // 'normal';
    die "unsupported difficulty" unless $difficulty =~ /\A(?:easy|normal|hard)\z/;
    my $moves = $request->{legal_moves};
    die "legal_moves must be an array" unless ref($moves) eq 'ARRAY';
    return { protocol_version => 1, selected_index => undef, reason => "no legal moves" } unless @$moves;

    my ($best_index, $best_score) = (0, -1e30);
    for my $i (0 .. $#$moves) {
        my $move = $moves->[$i];
        die "move must be a hash" unless ref($move) eq 'HASH';
        _validate_coordinate($move->{from}, "from");
        _validate_coordinate($move->{to}, "to");
        my $capture = _finite_number($move->{capture_value}, "capture_value");
        my $position = _finite_number($move->{position_value}, "position_value");
        my $mobility = _finite_number($move->{mobility_value}, "mobility_value");
        my $tie = _finite_number($move->{tie_breaker}, "tie_breaker");

        # Easy is deliberately less capture-greedy; all difficulty tuning stays
        # inside strategy scoring and cannot change Rust's legal-move authority.
        my $capture_weight = $difficulty eq 'easy' ? 350 : $difficulty eq 'hard' ? 1400 : 1000;
        my $position_weight = $difficulty eq 'hard' ? 12 : 10;
        my $score = $capture_weight * $capture + $position_weight * $position
                  + 2 * $mobility + 0.001 * $tie;
        if ($score > $best_score) { ($best_index, $best_score) = ($i, $score); }
    }
    return { protocol_version => 1, selected_index => 0 + $best_index, reason => "highest $difficulty heuristic score" };
}
1;
