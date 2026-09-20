; ModuleID = 'main_struct_sum/test.c'
source_filename = "main_struct_sum/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.test = type { i32, i32, i32, i32 }

@__const.main.test = private unnamed_addr constant %struct.test { i32 1, i32 2, i32 3, i32 4 }, align 4

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !10 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca %struct.test, align 4
  %7 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !18, metadata !DIExpression()), !dbg !19
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !20, metadata !DIExpression()), !dbg !21
  call void @llvm.dbg.declare(metadata ptr %6, metadata !22, metadata !DIExpression()), !dbg !29
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %6, ptr align 4 @__const.main.test, i64 16, i1 false), !dbg !29
  call void @llvm.dbg.declare(metadata ptr %7, metadata !30, metadata !DIExpression()), !dbg !31
  %8 = getelementptr inbounds %struct.test, ptr %6, i32 0, i32 0, !dbg !32
  %9 = load i32, ptr %8, align 4, !dbg !32
  %10 = getelementptr inbounds %struct.test, ptr %6, i32 0, i32 1, !dbg !33
  %11 = load i32, ptr %10, align 4, !dbg !33
  %12 = add nsw i32 %9, %11, !dbg !34
  %13 = getelementptr inbounds %struct.test, ptr %6, i32 0, i32 2, !dbg !35
  %14 = load i32, ptr %13, align 4, !dbg !35
  %15 = add nsw i32 %12, %14, !dbg !36
  %16 = getelementptr inbounds %struct.test, ptr %6, i32 0, i32 3, !dbg !37
  %17 = load i32, ptr %16, align 4, !dbg !37
  %18 = add nsw i32 %15, %17, !dbg !38
  store i32 %18, ptr %7, align 4, !dbg !31
  %19 = load i32, ptr %7, align 4, !dbg !39
  ret i32 %19, !dbg !40
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #2

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_struct_sum/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "b3db67f26904b028e266d8d85d8728db")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 8, type: !11, scopeLine: 9, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, !14}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !15, size: 64)
!15 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !16, size: 64)
!16 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!17 = !{}
!18 = !DILocalVariable(name: "argc", arg: 1, scope: !10, file: !1, line: 8, type: !13)
!19 = !DILocation(line: 8, column: 15, scope: !10)
!20 = !DILocalVariable(name: "argv", arg: 2, scope: !10, file: !1, line: 8, type: !14)
!21 = !DILocation(line: 8, column: 27, scope: !10)
!22 = !DILocalVariable(name: "test", scope: !10, file: !1, line: 10, type: !23)
!23 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "test", file: !1, line: 1, size: 128, elements: !24)
!24 = !{!25, !26, !27, !28}
!25 = !DIDerivedType(tag: DW_TAG_member, name: "a", scope: !23, file: !1, line: 2, baseType: !13, size: 32)
!26 = !DIDerivedType(tag: DW_TAG_member, name: "b", scope: !23, file: !1, line: 3, baseType: !13, size: 32, offset: 32)
!27 = !DIDerivedType(tag: DW_TAG_member, name: "c", scope: !23, file: !1, line: 4, baseType: !13, size: 32, offset: 64)
!28 = !DIDerivedType(tag: DW_TAG_member, name: "d", scope: !23, file: !1, line: 5, baseType: !13, size: 32, offset: 96)
!29 = !DILocation(line: 10, column: 14, scope: !10)
!30 = !DILocalVariable(name: "sum", scope: !10, file: !1, line: 11, type: !13)
!31 = !DILocation(line: 11, column: 6, scope: !10)
!32 = !DILocation(line: 11, column: 17, scope: !10)
!33 = !DILocation(line: 11, column: 26, scope: !10)
!34 = !DILocation(line: 11, column: 19, scope: !10)
!35 = !DILocation(line: 11, column: 35, scope: !10)
!36 = !DILocation(line: 11, column: 28, scope: !10)
!37 = !DILocation(line: 11, column: 44, scope: !10)
!38 = !DILocation(line: 11, column: 37, scope: !10)
!39 = !DILocation(line: 12, column: 9, scope: !10)
!40 = !DILocation(line: 12, column: 2, scope: !10)
