"""
Tests for ``libfec.Filing``: its sources, passes, threading and ``from_id``.

The fixtures (``sample_fec_file``, ``pac_fec_file``, …) live in conftest.py.
The primary one is tests/fixtures/1921705.fec: v8.5, F3N, filer C00900860
"Jason Byors for Congress", 20 itemizations (1 SA11AI, 13 SA11C, 1 SA11D,
5 SB17) in that file order, on lines 3-22.
"""
import builtins
import io
import mmap
import shutil
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.request
from array import array
from datetime import date

import pytest
from libfec.covers import Form3
from libfec.itemizations import Form3ElectionSummary, ScheduleA, ScheduleB
from libfec.parser import (
    FecParseError,
    Filing,
    Header,
    MissingMappingError,
    Record,
    Unknown,
)

ROW_TYPES = ["SA11AI"] + ["SA11C"] * 13 + ["SA11D"] + ["SB17"] * 5


def records(source) -> list[Record]:
    """Every raw record of a fresh `Filing(source)`."""
    return list(Filing(source).itemization_records)


class TestOpen:
    """Accepted sources, and what `Filing()` hands back"""

    def test_open_path_str(self, sample_fec_file):
        reader = Filing(str(sample_fec_file))

        assert isinstance(reader, Filing)
        assert len(list(reader.itemizations)) == 20

    def test_open_pathlib_path(self, sample_fec_file):
        """os.PathLike goes through os.fspath"""
        assert len(records(sample_fec_file)) == 20

    def test_open_bytes(self, sample_fec_bytes):
        assert len(records(sample_fec_bytes)) == 20

    def test_open_rejects_other_types(self):
        with pytest.raises(TypeError):
            Filing(12345)  # type: ignore[arg-type]  # invalid type, on purpose

    def test_open_missing_path_is_file_not_found(self, tmp_path):
        with pytest.raises(FileNotFoundError):
            Filing(str(tmp_path / "nope.fec"))

    def test_open_garbage_is_parse_error(self):
        with pytest.raises(ValueError):
            Filing(b"invalid fec data")

    def test_repr(self, sample_fec_file):
        assert repr(Filing(sample_fec_file)) == (
            "Filing(id='1921705', form_type='F3N', filer_id='C00900860')"
        )

    def test_no_len(self, sample_fec_file):
        """The record count is unknown without a full pass, so there is no __len__"""
        with pytest.raises(TypeError):
            len(Filing(sample_fec_file))  # type: ignore[arg-type]  # no __len__, on purpose

    def test_source_length(self, sample_fec_file):
        assert Filing(sample_fec_file).source_length == sample_fec_file.stat().st_size

    def test_reader_is_not_iterable(self, sample_fec_file):
        """`itemizations` / `itemization_records` are the only ways in"""
        with pytest.raises(TypeError):
            iter(Filing(sample_fec_file))  # type: ignore[call-overload]  # on purpose

    def test_fec_version(self, sample_fec_file):
        reader = Filing(sample_fec_file)

        assert reader.fec_version == "8.5"
        assert reader.fec_version == reader.header.fec_version


class TestItemizations:
    """`itemizations`: typed, in file order, one object per record"""

    def test_types_and_order(self, sample_fec_file):
        items = list(Filing(sample_fec_file).itemizations)

        assert [type(i) for i in items] == [ScheduleA] * 15 + [ScheduleB] * 5
        assert [i.form_type for i in items] == ROW_TYPES

    def test_typed_values(self, sample_fec_file):
        item = next(Filing(sample_fec_file).itemizations)

        assert isinstance(item, ScheduleA)
        assert item.contribution_amount == 500.0
        assert item.contribution_date == date(2025, 7, 7)

    def test_pac_count(self, pac_fec_file):
        assert sum(1 for _ in Filing(pac_fec_file).itemizations) == 1387

    def test_f99_zero_itemizations(self, f99_fec_file):
        """The F99 fixture is a [BEGINTEXT] filing with no itemizations"""
        reader = Filing(f99_fec_file)

        assert reader.form_type == "F99"
        assert list(reader.itemizations) == []

    def test_untyped_record_is_unknown(self, sample_fec_bytes):
        """A mapped record with no typed class comes back as `Unknown`, not `None`:
        here a cover-form row (`F99`) after the cover"""
        raw = sample_fec_bytes.replace(b"\nSB17\x1c", b"\nF99\x1c", 1)
        items = list(Filing(raw).itemizations)

        unknown = [i for i in items if isinstance(i, Unknown)]
        assert len(unknown) == 1
        assert unknown[0].form_type == "F99"
        assert isinstance(unknown[0].record, Record)
        assert unknown[0].record.row_type == "F99"
        assert unknown[0].to_dict() == dict(unknown[0].record)
        assert repr(unknown[0]) == f"Unknown(form_type='F99', line={unknown[0].record.line})"

    def test_supplement_is_typed(self, sample_fec_bytes):
        """A supplement (`F3S`) after the cover types like an itemization"""
        raw = sample_fec_bytes.replace(b"\nSB17\x1c", b"\nF3S\x1c", 1)
        items = list(Filing(raw).itemizations)

        assert not any(isinstance(i, Unknown) for i in items)
        (summary,) = [i for i in items if isinstance(i, Form3ElectionSummary)]
        assert summary.form_type == "F3S"


class TestItemizationRecords:
    """`itemization_records`: the same records as `itemizations`, raw"""

    def test_order_and_types(self, sample_fec_file):
        recs = records(sample_fec_file)

        assert [r.row_type for r in recs] == ROW_TYPES
        assert all(isinstance(r, Record) for r in recs)

    def test_lines(self, sample_fec_file):
        assert [r.line for r in records(sample_fec_file)] == list(range(3, 23))

    def test_typed_values(self, sample_fec_file):
        """The version is plumbed through, so columns come back typed"""
        record = records(sample_fec_file)[0]

        assert record["contribution_amount"] == 500.0
        assert record["contribution_date"] == date(2025, 7, 7)

    def test_one_to_one_with_itemizations(self, pac_fec_file):
        reader = Filing(pac_fec_file)
        pairs = list(zip(reader.itemizations, reader.itemization_records, strict=True))

        assert len(pairs) == 1387
        assert all(item.form_type == record.row_type for item, record in pairs)
        assert all(item == record.itemization for item, record in pairs)


class TestPasses:
    """Each property access is its own pass from the top of the filing"""

    def test_each_access_starts_over(self, sample_fec_file):
        reader = Filing(sample_fec_file)

        assert len(list(reader.itemizations)) == 20
        assert len(list(reader.itemizations)) == 20
        assert len(list(reader.itemization_records)) == 20

    def test_a_pass_is_single_use(self, sample_fec_file):
        items = Filing(sample_fec_file).itemizations

        assert iter(items) is items
        assert len(list(items)) == 20
        assert list(items) == []

    def test_passes_are_independent(self, sample_fec_bytes):
        reader = Filing(sample_fec_bytes)
        first, second = reader.itemization_records, reader.itemization_records

        assert next(first).line == 3
        assert next(first).line == 4
        assert next(second).line == 3

    def test_file_object_reads_once(self, sample_fec_bytes):
        reader = Filing(io.BytesIO(sample_fec_bytes))

        assert len(list(reader.itemizations)) == 20
        with pytest.raises(ValueError, match="only be read once"):
            reader.itemization_records

    def test_reopen_sees_the_same_records(self, pac_fec_file):
        reader = Filing(pac_fec_file)

        assert list(reader.itemization_records) == list(reader.itemization_records)


class TestHeaderAndCover:
    """`header`/`cover`/`cover_record` and the filer attributes, parsed eagerly"""

    def test_available_before_iteration(self, sample_fec_file):
        reader = Filing(sample_fec_file)

        assert isinstance(reader.header, Header)
        assert isinstance(reader.cover, Form3)
        assert isinstance(reader.cover_record, Record)

    def test_identity(self, sample_fec_file):
        reader = Filing(sample_fec_file)

        assert reader.header is reader.header
        assert reader.cover is reader.cover
        assert reader.cover_record is reader.cover_record

    def test_filer_attributes(self, sample_fec_file):
        reader = Filing(sample_fec_file)

        assert reader.form_type == "F3N"
        assert reader.filer_id == "C00900860"
        assert reader.filer_name == "Jason Byors for Congress"
        assert reader.report_code == "Q3"
        assert reader.coverage_from_date == date(2025, 7, 1)
        assert reader.coverage_through_date == date(2025, 9, 30)

    @pytest.mark.parametrize("raw", [b"00000101", b"-0010101"])
    def test_year_out_of_range_is_unparseable(self, sample_fec_bytes, raw):
        """A year below 1 can't be a `datetime.date`: reads never raise, the
        typed cover gives `None` and the raw record keeps the raw string."""
        bad = sample_fec_bytes.replace(b"\x1c20250701\x1c", b"\x1c" + raw + b"\x1c", 1)
        bad = bad.replace(b"\x1c20250707\x1c", b"\x1c" + raw + b"\x1c", 1)
        reader = Filing(bad)

        assert reader.coverage_from_date is None
        assert reader.cover.to_dict()["coverage_from_date"] is None
        assert reader.cover_record["coverage_from_date"] == raw.decode()
        record = next(reader.itemization_records)
        assert record["contribution_date"] == raw.decode()
        assert record.itemization.contribution_date is None

    def test_non_periodic_form_has_no_report_code(self, f99_fec_file):
        reader = Filing(f99_fec_file)

        assert reader.form_type == "F99"
        assert reader.report_code is None
        assert reader.coverage_from_date is None

    def test_cover_record_is_the_cover_line(self, sample_fec_file):
        cover_record = Filing(sample_fec_file).cover_record

        assert cover_record.row_type == "F3N"
        assert cover_record.line == 2
        assert cover_record["filer_committee_id_number"] == "C00900860"

    def test_cover_record_values(self, pac_fec_file):
        """`cover_record` follows the same rules as any Record (Q14-Q16, Q6):
        typed by name, raw by position, `row_type`/`line` from the record."""
        cover_record = Filing(pac_fec_file).cover_record

        assert cover_record["col_a_total_receipts"] == 83741.93
        assert cover_record["coverage_from_date"] == date(2023, 7, 1)
        assert cover_record[0] == "F3XN"
        assert cover_record.row_type == "F3XN"
        assert cover_record.line == 2

    def test_cover_record_keys_count(self, pac_fec_file):
        """pac_fec_file is F3XN/8.4; column_names_for_field("F3XN", "8.4")
        (checked directly against fec_parser::mappings on this tip) returns
        123 columns, including the deferred `_TODO_DUP` names."""
        assert len(Filing(pac_fec_file).cover_record) == 123

    def test_header_and_cover_survive_close(self, sample_fec_file):
        """They are parsed up front, so closing the source does not lose them"""
        reader = Filing(sample_fec_file)
        reader.close()

        assert reader.header.fec_version == "8.5"
        assert reader.cover.form_type == "F3N"
        assert reader.filer_id == "C00900860"


class TestId:
    """`reader.id`"""

    def test_id_from_path(self, sample_fec_file):
        assert Filing(sample_fec_file).id == "1921705"

    def test_id_none_for_bytes(self, sample_fec_bytes):
        assert Filing(sample_fec_bytes).id is None

    def test_id_strips_fec_prefix(self, sample_fec_file, tmp_path):
        prefixed = tmp_path / "FEC-1921705.fec"
        shutil.copyfile(sample_fec_file, prefixed)

        assert Filing(prefixed).id == "1921705"


class TestCloseAndContextManager:
    def test_context_manager_yields_self_and_closes(self, sample_fec_file):
        with Filing(sample_fec_file) as reader:
            assert isinstance(reader, Filing)
            assert not reader.closed

        assert reader.closed

    def test_new_pass_after_close_raises(self, sample_fec_file):
        reader = Filing(sample_fec_file)
        reader.close()

        with pytest.raises(ValueError, match="closed filing"):
            reader.itemizations

    def test_close_stops_live_passes(self, sample_fec_file):
        reader = Filing(sample_fec_file)
        items = reader.itemizations
        next(items)
        reader.close()

        with pytest.raises(ValueError, match="closed filing"):
            next(items)

    def test_close_idempotent(self, sample_fec_file):
        reader = Filing(sample_fec_file)
        reader.close()
        reader.close()

        assert reader.closed

    def test_closed_is_false_while_open(self, sample_fec_file):
        assert Filing(sample_fec_file).closed is False


class TestMissingMapping:
    def test_missing_mapping_is_raised_and_iteration_continues(self, sample_fec_bytes):
        """An unmapped row type raises, but the pass stays usable"""
        raw = sample_fec_bytes.replace(b"\nSA11C\x1c", b"\nZZZZ\x1c", 1)
        records = Filing(raw).itemization_records
        rows, errors = [], []

        while True:
            try:
                rows.append(next(records))
            except StopIteration:
                break
            except MissingMappingError as e:
                errors.append(e)

        assert len(errors) == 1
        assert (errors[0].row_type, errors[0].version, errors[0].line) == (
            "ZZZZ",
            "8.5",
            4,
        )
        # every row but the one that was renamed, still in file order
        expected = list(ROW_TYPES)
        expected.remove("SA11C")
        assert [r.row_type for r in rows] == expected

    def test_typed_pass_raises_too(self, sample_fec_bytes):
        """An unmapped record is not an `Unknown`: there is no Record to wrap"""
        raw = sample_fec_bytes.replace(b"\nSA11C\x1c", b"\nZZZZ\x1c", 1)

        with pytest.raises(MissingMappingError):
            list(Filing(raw).itemizations)


class TestThreading:
    """The GIL is released while records are pulled"""

    def test_gil_released(self, pac_fec_file):
        """A background thread makes progress while the main thread parses.

        The workload is duration- not count-based: a release build parses the
        263 KB fixture an order of magnitude faster than a debug one, so a fixed
        iteration count would finish before the ticker could say anything.
        """
        parse_for = 0.25  # seconds of wall time spent parsing
        ticks: list[float] = []
        stop = threading.Event()

        def ticker() -> None:
            while not stop.is_set():
                ticks.append(time.monotonic())
                time.sleep(0.001)

        thread = threading.Thread(target=ticker, daemon=True)
        thread.start()
        try:
            started = time.monotonic()
            while time.monotonic() - started < parse_for:
                assert sum(1 for _ in Filing(pac_fec_file).itemizations) == 1387
            elapsed = time.monotonic() - started
        finally:
            stop.set()
            thread.join(timeout=5)

        # Loose on purpose: a smoke test, not a benchmark.  The old eager
        # binding, which held the GIL for the whole parse, got ~0 ticks here.
        during = [t for t in ticks if t >= started]
        assert len(during) >= 10, f"only {len(during)} ticks in {elapsed:.3f}s"

    def test_many_readers_in_threads(self, pac_fec_file):
        """Four threads, four independent readers, no shared state"""
        counts: list[int] = []
        lock = threading.Lock()

        def run() -> None:
            n = sum(1 for _ in Filing(pac_fec_file).itemizations)
            with lock:
                counts.append(n)

        threads = [threading.Thread(target=run) for _ in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join(timeout=60)

        assert counts == [1387] * 4


class TestBufferSources:
    """Every bytes-like source goes through one zero-copy buffer path"""

    def test_open_bytearray(self, sample_fec_bytes):
        assert len(records(bytearray(sample_fec_bytes))) == 20

    def test_open_memoryview(self, sample_fec_bytes):
        assert len(records(memoryview(sample_fec_bytes))) == 20

    def test_open_memoryview_slice(self, sample_fec_bytes):
        """A strided memoryview is not contiguous: gathered into a Vec, then parsed

        Every other byte is not a filing, so the only sane outcomes are a parse
        error or a filing-shaped nothing — never a crash.
        """
        try:
            rows = records(memoryview(sample_fec_bytes)[::2])
        except FecParseError:
            return
        assert isinstance(rows, list)

    def test_open_mmap(self, sample_fec_file):
        with builtins.open(sample_fec_file, "rb") as f:
            with mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as mapped:
                assert len(records(mapped)) == 20

    def test_buffer_source_length(self, sample_fec_bytes):
        assert Filing(bytearray(sample_fec_bytes)).source_length == len(sample_fec_bytes)

    def test_buffer_source_has_no_id(self, sample_fec_bytes):
        """A buffer does not name itself"""
        assert Filing(memoryview(sample_fec_bytes)).id is None

    def test_non_byte_buffer_raises_typeerror(self):
        """`array('i')`, a NumPy float array, `memoryview(...).cast('I')`: not bytes-like"""
        with pytest.raises(TypeError, match="bytes-like"):
            Filing(array("i", [1, 2, 3]))  # type: ignore[arg-type]  # on purpose


class TestFileObjectSources:
    """Binary file objects are pulled a chunk at a time, never `.read()` whole"""

    def test_open_binary_file_object(self, sample_fec_file):
        with builtins.open(sample_fec_file, "rb") as f:
            assert len(records(f)) == 20

    def test_open_bytesio(self, sample_fec_bytes):
        assert len(records(io.BytesIO(sample_fec_bytes))) == 20

    def test_open_urlopen_like(self, sample_fec_bytes):
        """A response object: `read(n)` and nothing else useful"""

        class Response:
            def __init__(self, data):
                self._buf = io.BytesIO(data)

            def read(self, n):
                return self._buf.read(n)

        assert len(records(Response(sample_fec_bytes))) == 20

    def test_read_is_chunked_not_whole(self, pac_fec_bytes_source):
        """The 263 KB fixture takes several reads, each bounded by the chunk size"""
        source, sizes = pac_fec_bytes_source

        assert len(records(source)) == 1387
        assert len(sizes) > 1
        assert max(sizes) <= 64 * 1024

    def test_id_from_file_object_name(self, sample_fec_file):
        with builtins.open(sample_fec_file, "rb") as f:
            assert Filing(f).id == "1921705"

    def test_id_none_without_a_name(self, sample_fec_bytes):
        assert Filing(io.BytesIO(sample_fec_bytes)).id is None

    def test_source_length_from_fileno(self, sample_fec_file):
        with builtins.open(sample_fec_file, "rb") as f:
            assert Filing(f).source_length == sample_fec_file.stat().st_size

    def test_source_length_unknown_without_fileno(self, sample_fec_bytes):
        """`BytesIO.fileno()` raises; an unknown length is 0, not an error"""
        assert Filing(io.BytesIO(sample_fec_bytes)).source_length == 0


class TestSourceErrors:
    """Text-mode files, and exceptions raised by the source's own `read()`"""

    def test_text_mode_file_raises_typeerror(self, sample_fec_file):
        with builtins.open(sample_fec_file) as f:
            with pytest.raises(TypeError, match="'rb'"):
                Filing(f)  # type: ignore[arg-type]  # text mode, on purpose

    def test_stringio_raises_typeerror(self, sample_fec_content):
        with pytest.raises(TypeError, match="'rb'"):
            Filing(io.StringIO(sample_fec_content))  # type: ignore[arg-type]  # on purpose

    def test_read_returning_str_raises_typeerror(self, sample_fec_content):
        """Not an `io.TextIOBase`, but still hands back `str`: same message"""

        class TextLike:
            def read(self, n):
                return "HDR\x1cFEC\x1c8.5"

        with pytest.raises(TypeError, match="'rb'"):
            Filing(TextLike())  # type: ignore[arg-type]  # on purpose

    def test_read_returning_junk_raises_typeerror(self):
        class Junk:
            def read(self, n):
                return [1, 2, 3]

        with pytest.raises(TypeError, match="must return bytes"):
            Filing(Junk())  # type: ignore[arg-type]  # on purpose

    def test_read_error_propagates(self):
        """The source's exception comes back as itself, not as FecParseError"""

        class Boom:
            def read(self, n):
                raise ZeroDivisionError("boom")

        with pytest.raises(ZeroDivisionError, match="boom"):
            Filing(Boom())  # type: ignore[arg-type]  # on purpose

    def test_read_error_mid_iteration_propagates(self, sample_fec_bytes):
        """Same when the source fails after the header and cover are already parsed"""

        # The header and cover records end at byte 599 of the fixture, so 1 KB is
        # enough for `Filing()` to succeed and not enough to finish iterating.
        class BoomLater:
            def __init__(self, data):
                self._buf = io.BytesIO(data)

            def read(self, n):
                if self._buf.tell() >= 1024:
                    raise ZeroDivisionError("late boom")
                return self._buf.read(min(n, 512))

        reader = Filing(BoomLater(sample_fec_bytes))  # type: ignore[arg-type]  # on purpose

        with pytest.raises(ZeroDivisionError, match="late boom"):
            list(reader.itemizations)

    def test_read_returning_too_much_raises(self, sample_fec_bytes):
        """A source that ignores its size argument is a bug, not a buffer overrun"""

        class TooMuch:
            def read(self, n):
                return sample_fec_bytes * 100

        with pytest.raises(ValueError, match="more than asked for"):
            Filing(TooMuch())  # type: ignore[arg-type]  # on purpose


class TestSharedReaderThreading:
    """One pass, many threads — the GIL and the pass's mutexes must not deadlock

    A binary file object is the interesting case: pulling a record runs Python
    code (`read()`) from inside the pass's own locks, so a thread holding the GIL
    that blocks on one of those locks closes a cycle.
    """

    def test_one_file_object_reader_shared_by_threads(self, pac_fec_file):
        class SlowFile:
            """A real file whose `read` yields the GIL, to force interleaving."""

            def __init__(self, path):
                self._f = builtins.open(path, "rb")

            def read(self, n):
                data = self._f.read(n)
                time.sleep(0.0005)
                return data

            def close(self):
                self._f.close()

        source = SlowFile(pac_fec_file)
        records = Filing(source).itemization_records  # type: ignore[arg-type]  # a binary file object
        lines: list[int] = []
        guard = threading.Lock()
        failures: list[BaseException] = []

        def drain() -> None:
            try:
                while True:
                    try:
                        row = next(records)
                    except StopIteration:
                        return
                    with guard:
                        lines.append(row.line)
            except BaseException as e:  # noqa: BLE001  - reported, not swallowed
                with guard:
                    failures.append(e)

        threads = [threading.Thread(target=drain, daemon=True) for _ in range(4)]
        for t in threads:
            t.start()
        # Daemon threads plus an explicit timeout: a deadlock must fail the test,
        # not hang the suite.
        stuck = []
        for t in threads:
            t.join(timeout=30)
            if t.is_alive():
                stuck.append(t.name)
        source.close()

        assert not stuck, f"threads still alive after 30s (deadlock): {stuck}"
        assert not failures, f"worker raised: {failures!r}"
        assert len(lines) == 1387
        assert len(set(lines)) == 1387, "a record was delivered to more than one thread"

    def test_close_from_another_thread_while_reading(self, pac_fec_file):
        """`close()` holds the GIL and wants a pass's `inner`, which a pull may be holding"""

        class SlowFile:
            def __init__(self, path):
                self._f = builtins.open(path, "rb")

            def read(self, n):
                time.sleep(0.001)
                return self._f.read(n)

        reader = Filing(SlowFile(pac_fec_file))  # type: ignore[arg-type]  # file object
        started = threading.Event()

        def drain() -> None:
            try:
                for _ in reader.itemizations:
                    started.set()
            except ValueError:
                pass  # the expected "closed filing" once close() lands

        thread = threading.Thread(target=drain, daemon=True)
        thread.start()
        started.wait(timeout=30)
        reader.close()  # must not deadlock against the in-flight pull
        thread.join(timeout=30)

        assert not thread.is_alive(), "close() deadlocked against an in-flight pull"


def test_shared_reader_across_threads(pac_fec_file):
    """Four threads pulling from ONE pass: each record is delivered exactly once.

    Unlike ``TestSharedReaderThreading`` above, the source is a path — no
    Python code runs from inside the pass's locks — so on the GIL build
    this is a plain concurrency test. On a free-threaded build there is no
    GIL to serialize `__next__`, so this is the one that actually exercises
    concurrent Rust-side access to `pending`.
    """
    records = Filing(pac_fec_file).itemization_records
    seen: list[Record] = []
    lock = threading.Lock()

    def pull() -> None:
        for row in records:
            with lock:
                seen.append(row)

    threads = [threading.Thread(target=pull, daemon=True) for _ in range(4)]
    for t in threads:
        t.start()
    stuck = []
    for t in threads:
        t.join(timeout=30)
        if t.is_alive():
            stuck.append(t.name)

    assert not stuck, f"threads still alive after 30s (deadlock): {stuck}"
    assert len(seen) == 1387
    assert len({r.line for r in seen}) == 1387, "a record was delivered to more than one thread"


# A source whose `read()` calls back into the pass that is reading it. `inner`
# is not a reentrant lock, so this has to be refused, not waited on. Run in a
# subprocess: if the guard ever regresses this must time out, not hang the suite.
_REENTRANT_SCRIPT = """
import sys
import libfec


class Reentrant:
    def __init__(self, path, how):
        self._f = open(path, "rb")
        self._how = how
        self.reader = None
        self.records = None

    def read(self, n):
        if self.records is not None:
            try:
                next(self.records) if self._how == "next" else self.reader.close()
            except RuntimeError as e:
                print("REFUSED", type(e).__name__, e)
            except Exception as e:  # noqa: BLE001
                print("WRONG", type(e).__name__, e)
        return self._f.read(n)


source = Reentrant(sys.argv[1], sys.argv[2])
source.reader = libfec.Filing(source)
source.records = source.reader.itemization_records
print("ROWS", sum(1 for _ in source.records))
"""


class TestReentrantSource:
    @pytest.mark.parametrize("how", ["next", "close"])
    def test_source_reentering_its_own_reader_is_refused(self, sample_fec_file, how):
        try:
            result = subprocess.run(
                [sys.executable, "-c", _REENTRANT_SCRIPT, str(sample_fec_file), how],
                capture_output=True,
                text=True,
                timeout=60,
            )
        except subprocess.TimeoutExpired:
            pytest.fail(f"re-entrant {how}() deadlocked instead of raising")

        assert result.returncode == 0, result.stderr
        assert "REFUSED RuntimeError" in result.stdout, result.stdout
        assert "WRONG" not in result.stdout, result.stdout
        # The reader survives the refusal and still delivers the filing.
        assert "ROWS 20" in result.stdout, result.stdout

    def test_closed_is_answerable_during_a_pull(self, sample_fec_file):
        """`closed` must not block when this thread is the puller"""

        class Peeking:
            def __init__(self, path):
                self._f = builtins.open(path, "rb")
                self.reader = None
                self.seen = []

            def read(self, n):
                if self.reader is not None:
                    self.seen.append(self.reader.closed)
                return self._f.read(n)

        source = Peeking(sample_fec_file)
        source.reader = Filing(source)  # type: ignore[arg-type]  # a binary file object

        assert sum(1 for _ in source.reader.itemizations) == 20
        assert source.seen and not any(source.seen)


class TestFromId:
    """`Filing.from_id`: urllib → anonymous temp file → mmap"""

    @pytest.fixture
    def fake_urlopen(self, monkeypatch, sample_fec_bytes):
        requests: list[tuple[urllib.request.Request, float]] = []

        def urlopen(request, timeout):
            requests.append((request, timeout))
            return io.BytesIO(sample_fec_bytes)

        monkeypatch.setattr(urllib.request, "urlopen", urlopen)
        return requests

    @pytest.mark.parametrize("filing_id", [1921705, "1921705", "FEC-1921705", " FEC1921705 "])
    def test_id_spellings(self, fake_urlopen, filing_id):
        filing = Filing.from_id(filing_id)

        (request, timeout), = fake_urlopen
        assert request.full_url == "https://docquery.fec.gov/dcdev/posted/1921705.fec"
        assert request.get_header("User-agent").startswith("libfec-python/")
        assert timeout == 60.0
        assert filing.id == "1921705"

    def test_reads_like_a_path(self, fake_urlopen):
        filing = Filing.from_id(1921705, timeout=5)

        assert fake_urlopen[0][1] == 5
        assert repr(filing) == "Filing(id='1921705', form_type='F3N', filer_id='C00900860')"
        # Reopenable: the download is an mmap, not a one-shot file object.
        assert [r.row_type for r in filing.itemization_records] == ROW_TYPES
        assert len(list(filing.itemizations)) == 20

    @pytest.mark.parametrize("bad", ["", "FEC-", "12a4", "C00900860", -5])
    def test_malformed_id_is_value_error(self, fake_urlopen, bad):
        with pytest.raises(ValueError, match="not an FEC filing id"):
            Filing.from_id(bad)
        assert fake_urlopen == []

    def test_non_id_type_is_type_error(self, fake_urlopen):
        with pytest.raises(TypeError):
            Filing.from_id(1.5)  # type: ignore[arg-type]  # on purpose

    def test_http_error_propagates(self, monkeypatch):
        def urlopen(request, timeout):
            raise urllib.error.HTTPError(request.full_url, 404, "Not Found", {}, None)  # type: ignore[arg-type]

        monkeypatch.setattr(urllib.request, "urlopen", urlopen)
        with pytest.raises(urllib.error.HTTPError) as ei:
            Filing.from_id(99999999999)
        assert ei.value.code == 404

    @staticmethod
    def routed_urlopen(monkeypatch, routes):
        """Patch ``urlopen`` to answer each URL from ``routes`` (bytes or an
        HTTP status code) and return the list of URLs requested."""
        seen: list[tuple[str, float]] = []

        def urlopen(request, timeout):
            seen.append((request.full_url, timeout))
            answer = routes[request.full_url]
            if isinstance(answer, int):
                raise urllib.error.HTTPError(request.full_url, answer, "nope", {}, None)  # type: ignore[arg-type]
            return io.BytesIO(answer)

        monkeypatch.setattr(urllib.request, "urlopen", urlopen)
        return seen

    EFILE = "https://docquery.fec.gov/dcdev/posted/1958458.fec"
    PAPER = "https://docquery.fec.gov/paper/posted/1958458.fec"

    def test_paper_fallback_on_404(self, monkeypatch, sample_fec_bytes):
        seen = self.routed_urlopen(monkeypatch, {self.EFILE: 404, self.PAPER: sample_fec_bytes})

        filing = Filing.from_id(1958458, timeout=7)

        assert seen == [(self.EFILE, 7), (self.PAPER, 7)]
        assert filing.id == "1958458"
        assert len(list(filing.itemizations)) == 20

    def test_both_404_is_http_404_naming_both(self, monkeypatch):
        seen = self.routed_urlopen(monkeypatch, {self.EFILE: 404, self.PAPER: 404})

        with pytest.raises(urllib.error.HTTPError) as ei:
            Filing.from_id(1958458)

        assert ei.value.code == 404
        assert self.EFILE in str(ei.value) and self.PAPER in str(ei.value)
        assert ei.value.url == self.PAPER
        assert [url for url, _ in seen] == [self.EFILE, self.PAPER]

    def test_both_404_reraises_the_paper_error_readable(self, monkeypatch):
        bodies = {self.EFILE: io.BytesIO(b"dcdev says no"), self.PAPER: io.BytesIO(b"paper says no")}
        raised = []

        def urlopen(request, timeout):
            url = request.full_url
            err = urllib.error.HTTPError(url, 404, "Not Found", {}, bodies[url])  # type: ignore[arg-type]
            raised.append(err)
            raise err

        monkeypatch.setattr(urllib.request, "urlopen", urlopen)
        with pytest.raises(urllib.error.HTTPError) as ei:
            Filing.from_id(1958458)

        assert ei.value is raised[1]
        assert self.EFILE in ei.value.reason and self.PAPER in ei.value.reason
        assert ei.value.read() == b"paper says no"
        # The discarded dcdev 404 was released before the paper request.
        assert bodies[self.EFILE].closed

    def test_dcdev_404_body_is_released_before_fallback(self, monkeypatch, sample_fec_bytes):
        body = io.BytesIO(b"not here")
        closed_before_paper = []

        def urlopen(request, timeout):
            if request.full_url == self.EFILE:
                raise urllib.error.HTTPError(self.EFILE, 404, "Not Found", {}, body)  # type: ignore[arg-type]
            closed_before_paper.append(body.closed)
            return io.BytesIO(sample_fec_bytes)

        monkeypatch.setattr(urllib.request, "urlopen", urlopen)
        Filing.from_id(1958458)
        assert closed_before_paper == [True]

    @pytest.mark.parametrize("status", [403, 500, 503])
    def test_non_404_does_not_fall_back(self, monkeypatch, sample_fec_bytes, status):
        seen = self.routed_urlopen(monkeypatch, {self.EFILE: status, self.PAPER: sample_fec_bytes})

        with pytest.raises(urllib.error.HTTPError) as ei:
            Filing.from_id(1958458)

        assert ei.value.code == status
        assert [url for url, _ in seen] == [self.EFILE]

    def test_network_error_does_not_fall_back(self, monkeypatch):
        seen: list[str] = []

        def urlopen(request, timeout):
            seen.append(request.full_url)
            raise urllib.error.URLError("connection refused")

        monkeypatch.setattr(urllib.request, "urlopen", urlopen)
        with pytest.raises(urllib.error.URLError):
            Filing.from_id(1958458)
        assert seen == [self.EFILE]

    def test_paper_non_404_propagates(self, monkeypatch):
        self.routed_urlopen(monkeypatch, {self.EFILE: 404, self.PAPER: 500})

        with pytest.raises(urllib.error.HTTPError) as ei:
            Filing.from_id(1958458)
        assert ei.value.code == 500

    def test_empty_download_is_parse_error(self, monkeypatch):
        monkeypatch.setattr(urllib.request, "urlopen", lambda request, timeout: io.BytesIO(b""))
        with pytest.raises(FecParseError):
            Filing.from_id(1)

    @pytest.mark.network
    def test_live_download(self):
        filing = Filing.from_id(1721696)

        assert filing.filer_name == "PFIZER INC. PAC"
        assert sum(1 for _ in filing.itemizations) == 1387

    @pytest.mark.network
    def test_live_paper_download(self):
        filing = Filing.from_id(1958458)  # a paper F3P: 404 under /dcdev/

        assert filing.id == "1958458"
        assert filing.form_type.startswith("F3P")


@pytest.fixture
def pac_fec_bytes_source(pac_fec_file):
    """A file object over the 263 KB fixture that records every read size."""
    sizes: list[int] = []
    buf = io.BytesIO(pac_fec_file.read_bytes())

    class Recording:
        def read(self, n):
            sizes.append(n)
            return buf.read(n)

    return Recording(), sizes

