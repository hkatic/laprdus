"""A model of NVDA's configuration (config.ConfigManager and
config.AggregatedSection), for the tests of the add-on's install tasks and of
the driver's settings, without NVDA.

The logic follows NVDA's source/config/__init__.py, the same in 2019.3 and in
2026 where the tests touch it:
- conf.profiles holds the active profiles, the base configuration first; a
  profile is a ConfigObj, a dict of dicts (here plain dicts with a name).
- Reading a key walks the active profiles from the last activated one, then
  falls back on the spec's default; a section no profile has and the spec
  does not name raises KeyError, and both answers are cached.
- isSet(key) is True only where a profile holds the key itself.
- Writing a value goes into the last activated profile and only when it
  differs from the value read now (a default included), and marks that
  profile for saving (the base configuration is always saved).
- There is no __delitem__: `del section[key]` raises TypeError.
- listProfiles() names the profiles on disk; _getProfile(name) returns an
  active profile's object or loads one from disk into the cache NVDA saves.
"""
import copy


class Spec(object):
    """A setting's spec: its default and the conversion NVDA's validator
    makes ("integer(default=50)", "boolean(default=False)")."""

    def __init__(self, default, kind=None):
        self.default = default
        self.kind = kind or (type(default) if default is not None else None)

    def check(self, value):
        if self.kind is bool and isinstance(value, str):
            return value.strip().lower() in ("true", "1", "yes", "on")
        if self.kind in (int, float, bool) and not isinstance(value, self.kind):
            return self.kind(value)
        return value


class Profile(dict):
    """A profile's ConfigObj."""

    def __init__(self, name=None, data=None):
        dict.__init__(self, copy.deepcopy(data or {}))
        self.name = name
        self.filename = (name or "nvda") + ".ini"
        self.manual = False
        self.triggered = False


class AggregatedSection(object):
    def __init__(self, manager, path, spec, profiles):
        self.manager = manager
        self.path = path
        self._spec = spec
        self.profiles = profiles
        self._cache = {}

    @property
    def spec(self):
        return self._spec

    def __getitem__(self, key, checkValidity=True):
        try:
            val = self._cache[key]
        except KeyError:
            pass
        else:
            if val is KeyError:
                raise KeyError(key)
            return val
        spec = self._spec.get(key)
        foundSection = isinstance(spec, dict)
        subProfiles = []
        for profile in reversed(self.profiles):
            try:
                val = profile[key]
            except (KeyError, TypeError):
                subProfiles.append(None)
                continue
            if isinstance(val, dict):
                foundSection = True
                subProfiles.append(val)
            else:
                if checkValidity and isinstance(spec, Spec):
                    val = spec.check(val)
                self._cache[key] = val
                return val
        subProfiles.reverse()
        if not foundSection and isinstance(spec, Spec):
            self._cache[key] = spec.default
            return spec.default
        if not foundSection:
            self._cache[key] = KeyError
            raise KeyError(key)
        if spec is None:
            self._spec[key] = {}
            spec = self._spec[key]
        sect = self._cache[key] = AggregatedSection(self.manager, self.path + (key,), spec, subProfiles)
        return sect

    def __contains__(self, key):
        try:
            self[key]
            return True
        except KeyError:
            return False

    def get(self, key, default=None):
        try:
            return self[key]
        except KeyError:
            return default

    def isSet(self, key):
        for profile in self.profiles:
            if not profile:
                continue
            if key in profile:
                return True
        return False

    def __setitem__(self, key, val):
        spec = self._spec.get(key)
        if isinstance(spec, dict) or isinstance(val, dict):
            updateSect = self._getUpdateSection()
            updateSect[key] = val
            self.manager._markWriteProfileDirty()
            val = updateSect[key]
            cache = self._cache.get(key)
            if cache and cache is not KeyError:
                cache.profiles[-1] = val
                cache._cache.clear()
            elif cache is KeyError:
                del self._cache[key]
            return
        if isinstance(spec, Spec):
            val = spec.check(val)
        try:
            curVal = self.__getitem__(key, checkValidity=False)
        except KeyError:
            pass
        else:
            if val == curVal:
                return
        self._getUpdateSection()[key] = val
        self.manager._markWriteProfileDirty()
        self._cache[key] = val

    def _getUpdateSection(self):
        profile = self.profiles[-1]
        if profile is not None:
            return profile
        section = self.manager.rootSection
        profile = section.profiles[-1]
        for part in self.path:
            parentProfile = profile
            section = section[part]
            profile = section.profiles[-1]
            if profile is None:
                parentProfile[part] = {}
                profile = section.profiles[-1] = parentProfile[part]
        return profile


class ConfigManager(object):
    """config.conf. `base` is the base configuration (nvda.ini), `disk` the
    named profiles on disk ({name: dict}), `active` the names activated over
    the base, the last one last. `spec` is the configuration spec: a dict of
    dicts whose leaves are Spec objects."""

    def __init__(self, base=None, disk=None, active=(), spec=None):
        self.spec = spec if spec is not None else {"speech": {}}
        self.disk = dict((name, copy.deepcopy(data)) for name, data in (disk or {}).items())
        self._profileCache = {}
        self._dirtyProfiles = set()
        self.saved = {}
        self.profiles = [Profile(None, base)]
        for name in active:
            self.profiles.append(self._getProfile(name))
        self._rebuild()

    def _rebuild(self):
        self.rootSection = AggregatedSection(self, (), self.spec, self.profiles)

    def __getitem__(self, key):
        return self.rootSection[key]

    def __contains__(self, key):
        return key in self.rootSection

    def get(self, key, default=None):
        return self.rootSection.get(key, default)

    def listProfiles(self):
        for name in sorted(self.disk):
            yield name

    def _getProfile(self, name, load=True):
        try:
            return self._profileCache[name]
        except KeyError:
            if not load:
                raise KeyError(name)
        if name not in self.disk:
            raise IOError(name)
        profile = Profile(name, self.disk[name])
        self._profileCache[name] = profile
        return profile

    def activate(self, name):
        """A profile activated on top (triggered or by hand)."""
        self.profiles.append(self._getProfile(name))
        self._rebuild()

    def _markWriteProfileDirty(self):
        if len(self.profiles) == 1:
            return
        self._dirtyProfiles.add(self.profiles[-1].name)

    def save(self):
        """What NVDA writes: the base configuration, and every profile marked
        for saving (as the disk now holds them)."""
        self.saved = {None: copy.deepcopy(dict(self.profiles[0]))}
        for name in self._dirtyProfiles:
            data = copy.deepcopy(dict(self._profileCache[name]))
            self.saved[name] = data
            self.disk[name] = data
        self._dirtyProfiles.clear()
