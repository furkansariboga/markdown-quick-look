#!/usr/bin/env python3
"""Writes the Info.plist files of the app and its two extensions.

usage: make-plists.py <version> <output directory>
"""
import plistlib
import sys

# Only shown in the About window.
DEVELOPER = 'Furkan "Asil" Sarıboğa'
YEAR = 2026  # of this version

NAME = "Markdown Quick Look"
ID = "io.github.furkansariboga.MarkdownQuickLook"
MARKDOWN = "net.daringfireball.markdown"
OWN = "io.github.furkansariboga.markdown"
# Quick Look compares identifiers literally, and macOS picks one of the types that
# apps declare for a file. To find it: mdls -name kMDItemContentType <file>
TYPES = [MARKDOWN, OWN, "public.markdown", "net.ia.markdown", "net.multimarkdown.text", "com.rstudio.rmarkdown"]


def common(name, identifier, version, kind):
    return {
        "CFBundleDevelopmentRegion": "en",
        "CFBundleDisplayName": NAME,
        "CFBundleExecutable": name,
        "CFBundleIdentifier": identifier,
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleName": NAME,
        "CFBundlePackageType": kind,
        "CFBundleShortVersionString": version,
        "CFBundleSupportedPlatforms": ["MacOSX"],
        "CFBundleVersion": version,
        "LSMinimumSystemVersion": "10.15",
        "NSHumanReadableCopyright": f"© {YEAR} {DEVELOPER}",
    }


def extension(name, version, point, principal, attributes):
    info = common(name, f"{ID}.{name}", version, "XPC!")
    info["NSExtension"] = {
        "NSExtensionPointIdentifier": point,
        "NSExtensionPrincipalClass": principal,
        "NSExtensionAttributes": attributes,
    }
    return info


def main():
    version, output = sys.argv[1:]
    app = common("MarkdownQuickLook", ID, version, "APPL")
    app.update({
        "CFBundleIconFile": "AppIcon",
        "LSApplicationCategoryType": "public.app-category.utilities",
        "NSHighResolutionCapable": True,
        "NSPrincipalClass": "NSApplication",
        "NSSupportsAutomaticGraphicsSwitching": True,
        "CFBundleDocumentTypes": [{
            "CFBundleTypeName": "Markdown document",
            "CFBundleTypeRole": "Viewer",
            "LSHandlerRank": "Alternate",  # never becomes the default by itself
            "LSItemContentTypes": TYPES,
        }],
        "UTImportedTypeDeclarations": [{
            # New systems declare this one themselves.
            "UTTypeIdentifier": MARKDOWN,
            "UTTypeDescription": "Markdown document",
            "UTTypeConformsTo": ["public.plain-text"],
            "UTTypeTagSpecification": {"public.filename-extension": ["md", "markdown"]},
        }, {
            # The names that the systems do not know.
            "UTTypeIdentifier": OWN,
            "UTTypeDescription": "Markdown document",
            "UTTypeConformsTo": [MARKDOWN, "public.plain-text"],
            "UTTypeTagSpecification": {"public.filename-extension": ["mdown", "mkd", "mkdn", "mkdown", "mdwn", "mdtxt", "mdtext"]},
        }],
    })
    plists = {
        "App": app,
        "Preview": extension("Preview", version, "com.apple.quicklook.preview", "PreviewViewController",
                             {"QLSupportedContentTypes": TYPES, "QLSupportsSearchableItems": False}),
        "Thumbnail": extension("Thumbnail", version, "com.apple.quicklook.thumbnail", "ThumbnailProvider",
                               {"QLSupportedContentTypes": TYPES, "QLThumbnailMinimumDimension": 32}),
    }
    for name, content in plists.items():
        with open(f"{output}/{name}-Info.plist", "wb") as f:
            plistlib.dump(content, f)


main()
